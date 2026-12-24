//! The console, as a library.
//!
//! [`start`] brings a whole station up — showfile, engine, peer sync, devices,
//! outputs and the HTTP server — and hands back a [`Running`] describing where it
//! landed. The `pult-backend` binary is a command line around it, and the desktop
//! app in `pult-gui` is a window around the same call, so there is one definition
//! of what starting a console means.

pub mod api;
pub mod config;
pub mod demo;
pub mod engine;
pub mod error;
pub mod handle;
pub mod infra;
pub mod logging;
pub mod model;
pub mod state;
pub mod wing;

use std::{net::SocketAddr, sync::Arc};

use anyhow::Result;
use axum::{routing::get, Router};
use pult_schema::events::operation::NodeId;
use tokio::{sync::mpsc, task::JoinHandle};
use tower_http::cors::CorsLayer;
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    api::ws::{ws_handler, SubscriptionRegistry},
    engine::{EngineCommand, EngineHandle, ShowEngine},
    infra::connectors::OutputManager,
    infra::devices::{spawn_mdns_browser, DeviceManager},
    infra::identity,
    infra::plugins::PluginManager,
    infra::session::SessionManager,
    infra::showfile::{self, bundle::Bundle},
    infra::stations::{prune_stale, StationReporter, REPORT_INTERVAL},
    infra::sync::SyncManager,
    state::AppState,
};

pub use crate::config::Config;

/// The version of the console, as the crate records it. Reported over
/// `/api/config` so a frontend can say what it is talking to.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A station that is up. Holding this is what keeps it running: dropping
/// `serve` aborts the HTTP server.
pub struct Running {
    /// Where HTTP and the WebSocket are listening, with the port the OS actually
    /// gave out rather than the one that was asked for.
    pub http_addr: SocketAddr,
    pub sync_addr: SocketAddr,
    pub node_id: NodeId,
    pub engine: EngineHandle,
    pub plugins: crate::infra::plugins::PluginsHandle,
    /// The link to this station's peers, for a caller that wants to join one
    /// without going through discovery — which is what the tests want.
    pub sync: crate::infra::sync::SyncHandle,
    /// This station's log, where it was given one.
    pub log: Option<crate::logging::LogHandle>,
    /// Which of this station's clients are watching which peer's log.
    pub log_watchers: crate::logging::Watchers,
    /// Who is watching what this station's outputs — or a peer's — are putting on
    /// the wire.
    pub viewers: crate::infra::connectors::Viewers,
    /// The listening side, for `input.grab`.
    pub input: Option<crate::infra::connectors::input::InputHandle>,
    /// The sound, for the three audio RPCs.
    pub audio: Option<crate::infra::audio::AudioHandle>,
    /// What a station RPC needs to reach, as a plugin reaches it.
    ///
    /// Public so an integration test can call one the way a browser does — the
    /// alternative being to stand up a WebSocket to press a button, or to
    /// duplicate the RPC's own logic in the test and prove nothing about it.
    pub rpc: crate::api::rpcs::LocalRpcDeps,
    /// Where a view is pushed at the browsers, and where one from a peer arrives.
    pub updates: crate::engine::UpdateBroadcast,
    pub serve: JoinHandle<Result<()>>,
    /// This station's OpenHaunt device manager, for a test that has to tell it about a
    /// node without mDNS — which is every test, on a machine that may not multicast.
    pub devices: crate::infra::devices::DeviceHandle,
    /// MVR-xchange on this station, for a caller that wants to commit or apply
    /// without a browser to click in — which is what the tests want, the same way
    /// `sync` is here so a test can join a peer without going through discovery.
    pub xchange: crate::infra::interop::xchange::XchangeHandle,
    /// Which show this station has open, if it has one.
    pub bundle: Option<Bundle>,
    /// The show acts, for a caller that wants to take one without a browser to take
    /// it from — which is what the tests want, the same way `sync` is here so a test
    /// can join a peer without going through discovery.
    pub shows: ShowsHandle,
    /// Where a show act arrives. A station cannot open a show — opening one is this
    /// station stopping and another starting in its place — so it says what it was
    /// asked for and lets [`Console`] do it.
    switch: mpsc::Receiver<ShowSwitch>,
    /// Everything `start` spawned besides `serve`, so stopping is a thing that can
    /// actually be done rather than a thing that is hoped for.
    tasks: Vec<JoinHandle<()>>,
    /// The two that are *asked* to stop rather than aborted, kept apart so shutting
    /// down can wait for exactly them: the engine, so its writer commits what it is
    /// holding, and the session layer, so its mDNS service comes off the network.
    /// Everything else is aborted, and waiting on tasks that never end would be a
    /// timeout on every switch rather than a wait for anything.
    asked_to_stop: Vec<JoinHandle<()>>,
    /// Both handles on the showfile. Closed rather than dropped, which is what
    /// checkpoints the WAL — a `-wal` left beside a bundle somebody is about to copy
    /// is a copy that is missing the last few writes.
    pools: Vec<Arc<sqlx::SqlitePool>>,
    /// This station's mDNS browse daemon, which runs on a thread of its own and so
    /// outlives every task unless it is told not to.
    devices_mdns: infra::devices::DeviceBrowser,
    /// For telling the session layer to take its service off the network.
    session: crate::infra::session::SessionHandle,
    /// For telling every open WebSocket the same, and why — see `AppState::stopping`.
    stopping: tokio::sync::watch::Sender<Option<String>>,
}

/// What a show act asks the console to do next.
///
/// Every one of these is "stop this station and start another one", because a
/// station is built around one showfile from `start` down: the pools, the engine's
/// state, the asset store, the plugins the roster asked for. Swapping the show
/// underneath all that would be a second definition of what opening a show means,
/// and the two would drift.
#[derive(Debug, Clone)]
pub enum ShowSwitch {
    Open {
        path: std::path::PathBuf,
        /// A session to join once the new station is up, for the welcome screen's
        /// "join what is already on the network": a station has to have a show
        /// before it can be handed one.
        then_join: Option<Uuid>,
        /// A demo to put in it once it is open, for the welcome screen's cards.
        ///
        /// Carried on the switch rather than seeded before it, because seeding is a
        /// hundred writes through an engine, and the engine that will hold this show
        /// does not exist until the station has started.
        demo: Option<demo::Demo>,
        /// Walk an older show up to this build first: somebody was asked, and said so.
        upgrade: bool,
    },
    Close,
    Restore {
        version: Uuid,
    },
    SaveAs {
        path: std::path::PathBuf,
    },
}

impl ShowSwitch {
    /// What this act is, in the words a browser puts on its switching screen.
    ///
    /// The bundle's folder name rather than its path: the path is the station's
    /// business, and a tablet showing "/Users/somebody/Shows/…" is showing the
    /// wrong thing. The show's own name is not known here — it is a row in a
    /// database this station is about to close.
    pub fn describe(&self) -> String {
        let folder = |path: &std::path::Path| {
            path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
        };
        match self {
            ShowSwitch::Open { path, demo: Some(demo), .. } => {
                format!("making {} in {}", demo.title(), folder(path))
            }
            ShowSwitch::Open { path, .. } => format!("opening {}", folder(path)),
            ShowSwitch::Close => "closing the show".to_string(),
            ShowSwitch::Restore { .. } => "restoring a version".to_string(),
            ShowSwitch::SaveAs { path } => format!("saving a copy as {}", folder(path)),
        }
    }
}

/// What the show RPCs reach: somewhere to send an act, and what to say about the
/// show that is open.
#[derive(Clone)]
pub struct ShowsHandle {
    tx: mpsc::Sender<ShowSwitch>,
    pub bundle: Option<Bundle>,
    pub shows_dir: Option<std::path::PathBuf>,
    /// See `Config::waiting_to_upgrade`.
    pub waiting_to_upgrade: Option<std::path::PathBuf>,
}

impl ShowsHandle {
    /// A handle with no console behind it: a station started by [`start`] directly,
    /// which is what a test does. Asking it anything says so rather than pretending —
    /// the same shape `logging::detached` takes for a station with no log.
    pub fn detached() -> ShowsHandle {
        let (tx, _nobody) = mpsc::channel(1);
        ShowsHandle { tx, bundle: None, shows_dir: None, waiting_to_upgrade: None }
    }

    /// Ask the console to do this next.
    ///
    /// Answering before it happens is the point: the act is this station stopping,
    /// so a caller that waited for it to finish would be waiting on its own socket
    /// being closed. The client sees a disconnect and reconnects, which it already
    /// does for every other reason a station goes away.
    pub async fn ask(&self, switch: ShowSwitch) -> Result<(), String> {
        self.tx
            .send(switch)
            .await
            .map_err(|_| "this console cannot open shows".to_string())
    }
}

impl Running {
    /// Stop everything this station started, and wait for the disk to settle.
    ///
    /// The order matters. The engine and the session layer are *asked* first, so the
    /// engine's writer commits what it is holding and the session takes its mDNS
    /// service off the network — a station that vanished while still advertising is
    /// one a browser goes on offering to join. Everything else is aborted, because
    /// nothing else is holding state that outlives the process. The pools are closed
    /// last, which checkpoints the WAL: a bundle about to be copied has to be whole.
    ///
    /// `because` is what the browsers are told — "opening Festival.pult", "closing
    /// the show" — so a page that did not press the button can draw the same
    /// switching screen as the one that did, rather than a console that stopped
    /// answering.
    /// Stop this station the way `kill -9` or a pulled power cable does: nothing is
    /// asked, nothing is flushed, nobody is told. Its sockets close — which is what the
    /// operating system does for a killed process, and what a peer sees as the link
    /// going — and every task it started stops where it stands.
    ///
    /// For the failover tests, which are about what the station that is *left* does.
    /// `shutdown` is the opposite of the case being proved: it says goodbye.
    #[doc(hidden)]
    pub async fn kill(self) {
        self.sync.disconnect_all().await;
        self.serve.abort();
        for task in self.tasks.iter().chain(self.asked_to_stop.iter()) {
            task.abort();
        }
        let _ = self.serve.await;
        for task in self.tasks.into_iter().chain(self.asked_to_stop) {
            let _ = task.await;
        }
        // A thread rather than a task, so it would otherwise go on advertising a
        // station that is no longer there.
        self.devices_mdns.shutdown();
    }

    /// Answer one station RPC, the way a browser's WebSocket does.
    ///
    /// Here so that a test can press a button rather than reimplement one. The caller
    /// is nobody, so writes are attributed to the default user — which is what every
    /// path without a browser behind it already does.
    pub async fn call_rpc(
        &self,
        method: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        crate::api::rpcs::dispatch(method, args, &self.rpc).await
    }

    pub async fn shutdown(self, because: &str) {
        // The browsers first, because a socket left open would go on talking to an
        // engine that is about to stop — and a page that is told lets go, reconnects
        // onto whatever takes this station's place, and finds out what show it is
        // now looking at.
        let _ = self.stopping.send(Some(because.to_string()));
        // Asked rather than aborted: this is what flushes the writer's queue and
        // what takes the mDNS service off the network.
        let _ = self.engine.0.send(crate::engine::EngineCommand::Stop).await;
        let _ = self.session.0.send(crate::infra::session::SessionCommand::Stop).await;
        let mut asked = self.asked_to_stop;
        // Bounded, because a station that will not stop must not keep an operator
        // from their next show.
        let _ = tokio::time::timeout(STOPPING_WITHIN, async {
            for task in &mut asked {
                let _ = task.await;
            }
        })
        .await;

        self.devices_mdns.shutdown();
        self.serve.abort();
        for task in self.tasks.iter().chain(asked.iter()) {
            task.abort();
        }
        // `is_finished` guards the two above, which may already have stopped on their
        // own and been awaited: a `JoinHandle` polled twice panics.
        // **Awaited**, not merely aborted. `abort` is a request that lands at the
        // task's next suspension point, and until it does, the listener is still
        // bound — so the station starting in this one's place would try to bind a
        // port that has not been given back yet, fail, and come up with no show at
        // all. That is a real bug this line is the fix for, and it looked like a
        // console that simply never came back.
        let _ = self.serve.await;
        for task in self.tasks.into_iter().chain(asked) {
            if !task.is_finished() {
                let _ = task.await;
            }
        }

        for pool in &self.pools {
            pool.close().await;
        }
    }
}

/// How often a console waiting on an upgrade looks for a station that has made it.
const LOOK_FOR_AN_UPGRADE_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// A show an upgrade would have to touch, as a console waits for it: where it is and
/// which show it is. `None` where the file cannot say, which waits for nothing.
async fn waiting_for(path: &std::path::Path) -> Option<(std::path::PathBuf, Vec<Uuid>)> {
    let bundle = Bundle::open(path).ok()?;
    let ids = showfile::upgrade::show_ids_of(&bundle.db_path()).await;
    (!ids.is_empty()).then(|| (bundle.path().to_path_buf(), ids))
}

/// How long a station gets to stop tidily before it is stopped untidily.
const STOPPING_WITHIN: std::time::Duration = std::time::Duration::from_secs(2);

/// A console, which outlives the stations it runs.
///
/// The distinction this draws is the whole of what makes opening a show possible.
/// [`start`] brings up a *station*: one showfile, one engine, one set of sockets.
/// A `Console` is the process around it — it holds the configuration, keeps the port
/// across a switch so a tablet does not have to be told a new address, and starts
/// the next station when the last one is asked to make way.
///
/// Both binaries run one. Tests call [`start`] directly, because a test wants a
/// station and not a process.
pub struct Console {
    config: Config,
    running: Option<Running>,
    /// The show this console could not open without an upgrade, and which show it is:
    /// see [`Console::upgraded_elsewhere`].
    waiting: Option<(std::path::PathBuf, Vec<Uuid>)>,
}

impl Console {
    pub async fn start(mut config: Config) -> Result<Console> {
        let mut waiting = None;
        let running = match start(config.clone()).await {
            Ok(running) => running,
            // A show this console was told to open by itself — a reboot, `--show` —
            // that an upgrade would have to touch. Nobody is here to be asked, so it
            // comes up with no show open: the welcome screen offers the upgrade, and
            // the console waits for another station to have made it.
            Err(e) if e.downcast_ref::<showfile::NeedsUpgrade>().is_some() => {
                warn!("[shows] {e:#}");
                let path = config.show.take().unwrap_or_default();
                waiting = waiting_for(&path).await;
                config.waiting_to_upgrade = waiting.as_ref().map(|(path, _)| path.clone());
                start(config.clone()).await?
            }
            Err(e) => return Err(e),
        };
        config.upgrade = false;
        config.waiting_to_upgrade = None;
        remember_this_show(&running);
        Ok(Console { config, running: Some(running), waiting })
    }

    /// The show acts, for a caller that has no browser to take one from — a test,
    /// or a binary that wants to open a show without one.
    pub fn shows(&self) -> ShowsHandle {
        self.running
            .as_ref()
            .map(|running| running.shows.clone())
            .unwrap_or_else(ShowsHandle::detached)
    }

    /// The station currently running, for a caller that wants to act on the show
    /// this console has open without a browser to act through.
    ///
    /// A *station's* handle: a switch stops that station and starts another, so a
    /// handle taken before one is a handle to a console that is gone. Ask again.
    pub fn engine(&self) -> Option<EngineHandle> {
        self.running.as_ref().map(|running| running.engine.clone())
    }

    /// Join the station at a sync address, as `session.joinAt` does, for a binary told
    /// to at start-up. Answers what the session manager said.
    pub async fn join_at(&self, addr: SocketAddr) -> Result<(), String> {
        let Some(running) = self.running.as_ref() else { return Err("no station".into()) };
        running.session.join_at(addr).await
    }

    /// The link to this console's peers, for the same kind of caller.
    pub fn sync(&self) -> Option<crate::infra::sync::SyncHandle> {
        self.running.as_ref().map(|running| running.sync.clone())
    }

    /// Where the running station's sync link listens, for a caller joining another
    /// station to it.
    pub fn sync_addr(&self) -> SocketAddr {
        self.running.as_ref().map(|r| r.sync_addr).unwrap_or_else(|| {
            SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, 0))
        })
    }

    pub fn http_addr(&self) -> SocketAddr {
        self.running.as_ref().map(|r| r.http_addr).unwrap_or_else(|| {
            SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, 0))
        })
    }

    /// Run until the HTTP server stops, opening whatever shows it is asked for on
    /// the way.
    pub async fn serve(mut self) -> Result<()> {
        let mut look = tokio::time::interval(LOOK_FOR_AN_UPGRADE_EVERY);
        loop {
            let asked = {
                let waiting = self.waiting.is_some();
                let Some(running) = self.running.as_mut() else { return Ok(()) };
                tokio::select! {
                    served = &mut running.serve => return served?,
                    asked = running.switch.recv() => match asked {
                        Some(asked) => asked,
                        // Nothing can ask any more, which means the station is gone.
                        None => return Ok(()),
                    },
                    _ = look.tick(), if waiting => match self.upgraded_elsewhere().await {
                        Some(asked) => asked,
                        None => continue,
                    },
                }
            };
            self.switch_to(asked).await?;
        }
    }

    /// Whether the show this console is waiting on has been upgraded by another
    /// station, and if so the act that opens it here.
    ///
    /// **One station's yes is the show's.** The user asked for it that way: the
    /// question "upgrade this show?" is about the show, and asking it again at every
    /// station in the rig is three dialogs for one decision, one of them on a Pi
    /// nobody has a screen on. Two ways to know, and both mean a station *on this
    /// build* runs the show: a session advertising it at this generation (an advert
    /// from an older build says no generation, so a deploy half done upgrades
    /// nothing), or the remembered leader's show arriving over a sync link — which
    /// only links at all between stations of one protocol, and so of one generation.
    async fn upgraded_elsewhere(&self) -> Option<ShowSwitch> {
        let (path, show_ids) = self.waiting.clone()?;
        let engine = &self.running.as_ref()?.engine;

        use pult_schema::path::PathSegment;
        let session = engine.get(vec![PathSegment::Key("session".into())]).await.ok();
        let advertised = session
            .and_then(|s| serde_json::from_value::<pult_schema::types::session::SessionState>(s).ok())
            .and_then(|s| {
                s.discovered.into_iter().find(|d| {
                    show_ids.contains(&d.show_id) && d.generation == Some(showfile::upgrade::CURRENT)
                })
            });
        let linked = engine
            .get(vec![PathSegment::Key("show".into())])
            .await
            .ok()
            .and_then(|show| serde_json::from_value::<Uuid>(show["id"].clone()).ok())
            .is_some_and(|id| show_ids.contains(&id));
        if advertised.is_none() && !linked {
            return None;
        }
        info!(
            "[shows] another station on this build runs {}: upgrading it here too",
            path.display()
        );
        Some(ShowSwitch::Open {
            path,
            then_join: advertised.map(|d| d.session_id),
            demo: None,
            upgrade: true,
        })
    }

    async fn switch_to(&mut self, asked: ShowSwitch) -> Result<()> {
        let Some(running) = self.running.take() else { return Ok(()) };
        let was = self.config.show.clone();
        // Whatever this act is, it answers what the console was waiting for — an
        // upgrade made here, or a different show opened instead.
        self.waiting = None;
        self.config.waiting_to_upgrade = None;

        // The ports the OS actually gave out, pinned before the listener goes: a
        // console started with `--port 0` must not move to a different port every
        // time somebody opens a show, because the address is what an operator typed
        // into the tablet at the back of the room.
        self.config.port = running.http_addr.port();
        self.config.sync_port = running.sync_addr.port();
        let bundle = running.bundle.clone();
        running.shutdown(&asked.describe()).await;

        let mut then_join = None;
        match asked {
            ShowSwitch::Open { path, then_join: join, demo, upgrade } => {
                self.config.show = Some(path);
                self.config.upgrade = upgrade;
                // Only for this start. A demo is seeded once into a show with no rig
                // in it, and leaving the flag on would mean every later restart
                // trying again — which the seeder itself refuses, but which would
                // also mean a console that reopened this show years later still
                // carrying the instruction.
                self.config.demo = demo;
                then_join = join;
            }
            ShowSwitch::Close => self.config.show = None,
            ShowSwitch::Restore { version } => match bundle.as_ref() {
                Some(bundle) => {
                    if let Err(e) = showfile::versions::restore(bundle, version) {
                        // The show that was open is put back unchanged, which is the
                        // honest failure: nothing was copied over it.
                        warn!("[shows] could not restore that version: {e:#}");
                    }
                }
                None => warn!("[shows] there is no show to restore into"),
            },
            ShowSwitch::SaveAs { path } => match bundle.as_ref() {
                Some(bundle) => match bundle.copy_to(&path) {
                    Ok(copy) => {
                        // A copy is a new show to the network. Two bundles carrying
                        // one id would find each other over mDNS and merge.
                        if let Err(e) = showfile::bundle::becomes_its_own_show(&copy).await {
                            warn!("[shows] the copy kept the original's id: {e:#}");
                        }
                        self.config.show = Some(copy.path().to_path_buf());
                    }
                    Err(e) => warn!("[shows] could not save a copy: {e:#}"),
                },
                None => warn!("[shows] there is no show to save a copy of"),
            },
        }

        let starting = self.config.clone();
        self.config.demo = None;
        self.config.upgrade = false;
        let running = match start(starting).await {
            Ok(running) => running,
            Err(e) => {
                // The show that was asked for will not open. Falling back to the one
                // that was open would be worse than it sounds — it was closed, and
                // whatever is wrong with the new one is wrong with the operator's
                // *intent* — so the console comes up with no show and says so, which
                // is a state the welcome screen already knows how to be.
                warn!("[shows] {e:#}");
                self.config.show = None;
                let recovered = start(self.config.clone()).await;
                match recovered {
                    Ok(running) => running,
                    Err(e) => {
                        // Twice is not a show problem. Put the old path back so
                        // whoever reads the config sees what was being attempted.
                        self.config.show = was;
                        return Err(e);
                    }
                }
            }
        };
        remember_this_show(&running);
        if let Some(session_id) = then_join {
            if let Err(e) = running.session.join_session(session_id).await {
                warn!("[shows] could not join that session: {e}");
            }
        }
        self.running = Some(running);
        Ok(())
    }
}

/// Put this show at the top of the recently opened list.
fn remember_this_show(running: &Running) {
    if let Some(bundle) = &running.bundle {
        showfile::recent::remember(bundle.path());
    }
}

/// Bring a console up.
///
/// The listener is bound before anything advertises an address, because a
/// `port: 0` station has to know its own port before it can tell its peers where
/// to fetch assets from.
pub async fn start(config: Config) -> Result<Running> {
    // A console with no show open is a real state, and the one it comes up in when
    // nobody named a show: everything below runs, against a database that is never
    // written anywhere. See `Config::show`.
    let bundle = match &config.show {
        Some(path) => Some(Bundle::open_or_create(path)?),
        None => None,
    };
    let pool = Arc::new(match &bundle {
        Some(bundle) => {
            let upgrade =
                if config.upgrade { showfile::Upgrade::InPlace } else { showfile::Upgrade::No };
            showfile::open_with(&bundle.db_path(), upgrade).await?
        }
        None => showfile::open_in_memory().await?,
    });
    // Opened after `open` has migrated the file, and never used for reading.
    let write_pool = match &bundle {
        None => None,
        Some(bundle) => match showfile::open_for_writing(&bundle.db_path()).await {
            Ok(second) => Some(Arc::new(second)),
            Err(e) => {
                // Not fatal: the writer falls back to sharing the read pool, which is
                // how it behaves for an in-memory show anyway. A console that cannot
                // open a second handle to its own showfile should still open the show.
                tracing::warn!("[start] could not open a second showfile handle: {e}");
                None
            }
        },
    };
    // Both handles, so shutdown can close them and checkpoint the WAL.
    let pools: Vec<Arc<sqlx::SqlitePool>> =
        std::iter::once(pool.clone()).chain(write_pool.clone()).collect();
    // The bytes, which are files in the bundle, and the rows that describe them. A
    // console with no show open has nowhere to put any, and this is what says so.
    let assets = crate::infra::assets::AssetStore::new(
        bundle.as_ref().map(|bundle| bundle.assets_dir()),
        pool.clone(),
    );
    // With the machine rather than with the show: a folder is a thing somebody
    // copies, and an id that traveled with it would make the second machine to open
    // the show a second claimant of the first one's outputs.
    let node_id = config
        .node_id
        .map(NodeId)
        .unwrap_or_else(|| identity::load_or_create(config.identity.as_deref()));

    // Stamped on the log as early as there is an answer, because everything from
    // here down is worth attributing — a port that will not bind and a showfile
    // that complains both happen in the next few lines, and a line carrying the nil
    // uuid is a line no peer's panel can place.
    if let Some(log) = &config.log {
        log.set_node_id(node_id.0);
    }

    // Which cable each service goes out on. Built before anything binds, because
    // everything below asks it — and it holds what each service was told as well as
    // what it managed, which is what the `Station` row carries to a console in
    // another room.
    let net = crate::infra::net::Network::new(crate::infra::preferences::load().network);

    // Bound first: `--port 0` is a real case for a second console on one machine,
    // and the station row published below has to carry the port that was given
    // out rather than the zero that was asked for.
    //
    // `config.bind` is what a library caller asked for and wins; `None` takes the
    // station's `[network] http` preference. A *listener* whose named interface is
    // missing falls back to every one of them rather than refusing — see
    // `infra::net`, where the reason is written down: the page is how the setting
    // gets fixed.
    let bind = config.bind.unwrap_or_else(|| {
        net.bind_listener(
            pult_schema::types::network::NetService::Http,
            "the console's page",
            net.prefs().http.as_deref(),
        )
        .map(std::net::IpAddr::V4)
        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
    });
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(bind, config.port)).await?;
    let http_addr = listener.local_addr()?;
    // And on loopback, when that is one cable rather than all of them: the desktop
    // window opens `http://localhost`, and a console kept to `en0` answered nobody on
    // this machine — the Mac Mini at the gig showed a blank window over a working
    // station. Loopback reaches no network, so this offers nothing the setting meant to
    // keep off a cable. Best effort: something else on that port is a warning.
    let loopback = if bind.is_unspecified() || bind.is_loopback() {
        None
    } else {
        match tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], http_addr.port()))).await {
            Ok(listener) => Some(listener),
            Err(e) => {
                warn!("[http] could not also listen on localhost:{}: {e}", http_addr.port());
                None
            }
        }
    };

    // Every task this station starts, so it can be stopped again. Opening a show is
    // this station stopping and another one taking its place, and a `tokio::spawn`
    // nobody kept a handle on would outlive both.
    let mut tasks: Vec<JoinHandle<()>> = Vec::new();
    // Where a show act goes. Small: these arrive one at a time from a person, and a
    // queue of them would be a queue of consoles to become.
    let (switch_tx, switch_rx) = mpsc::channel::<ShowSwitch>(4);
    // And how every open socket is told this station is going away, and why; see
    // `AppState::stopping`.
    let (stopping, stopping_rx) = tokio::sync::watch::channel(None);
    let shows = ShowsHandle {
        tx: switch_tx,
        bundle: bundle.clone(),
        shows_dir: shows_dir(&config),
        waiting_to_upgrade: config.waiting_to_upgrade.clone(),
    };

    let log_watchers = crate::logging::Watchers::default();
    // Who is looking at what leaves this station. Owned here rather than by the
    // output manager, because both ends of the question reach it: a browser asks
    // through an RPC, and a peer asks down a sync link, and the connector cannot
    // tell them apart.
    let viewers = crate::infra::connectors::Viewers::default();

    let (engine_tx, engine_rx) = mpsc::channel::<EngineCommand>(256);
    // A queue per source class in front of that channel, so a plugin in a write loop
    // or a peer replaying twenty minutes of oplog cannot crowd out the operator whose
    // fader is waiting. See `engine::admission`.
    let admission = crate::engine::admission::start(engine_tx);
    use crate::engine::admission::Source;

    // The console's own machinery: playback, flows, devices, the reporter, the
    // pruner. Frequent, cheap, and nobody is watching its latency.
    let engine_handle = EngineHandle::for_source(&admission, Source::Station);
    // A person at a desk or a tablet. The one class whose latency is felt.
    let operator_handle = EngineHandle::for_source(&admission, Source::Operator);
    // Another station replaying what this one missed: bulk, and latency-insensitive
    // by nature, since it is replaying the past.
    let peer_handle = EngineHandle::for_source(&admission, Source::Peer);
    // A guest. The class most likely to be a runaway loop, and the one whose flood
    // must land on itself.
    let plugin_handle_engine = EngineHandle::for_source(&admission, Source::Plugin);

    // What the browsers on this station say they are costing themselves. LOCAL, and
    // owned here rather than by the engine: a page's row is written by a report and
    // removed by a disconnect, neither of which is a change to the show.
    let clients = crate::infra::clients::ClientRegistry::new(engine_handle.clone());
    // The process's wing, where `main` installed one: this station runs it, and shows
    // it to the page that claims it.
    let wing = config
        .wing
        .clone()
        .map(|handle| crate::infra::wing::WingStation::new(handle, engine_handle.clone()));

    let (mut sync_mgr, sync_handle, sync_addr) =
        SyncManager::bind(node_id, config.sync_port, peer_handle.clone(), config.log.clone())
            .await?;
    info!("peer sync on {sync_addr}");

    let (mut engine, broadcast) =
        ShowEngine::new_with_write_pool(
            node_id,
            engine_rx,
            pool.clone(),
            // Its own connection to the same file. WAL lets it hold a group commit
            // open without a peer's catch-up read queueing behind it.
            write_pool,
            Some(sync_handle.clone()),
        );
    // Now that the broadcast exists, a peer link can carry a view both ways: an ask
    // arriving, and a drawn view going back to whoever asked.
    sync_mgr.watching_outputs(viewers.clone(), broadcast.clone());
    sync_mgr.reporting_clock_skew(config.clock_skew_ms);

    // Every node browses for OpenHaunt devices; only the one leading the session
    // adopts or commands any of them.
    let (device_mgr, device_handle, device_directory) =
        DeviceManager::new(node_id, engine_handle.clone(), config.openhaunt_broker_port);
    let device_mgr = device_mgr.with_net(net.clone());
    tasks.push(tokio::spawn(device_mgr.run()));
    let devices_mdns = spawn_mdns_browser(device_handle.clone(), net.clone());

    // Which outputs exist is show data now. The manager reconciles against the
    // `outputs` collection, and the engine hands it that collection whenever it
    // changes — including once at load, so a saved show comes up sending.
    let (output_mgr, output, frame_costs) = OutputManager::new(
        node_id,
        engine_handle.clone(),
        Some((device_directory.clone(), device_handle.clone())),
        net.clone(),
    );
    // The wing is run by this station rather than a page (`infra/wing_control/`), and
    // the motors read the output's own patch.
    let wing_output = output.clone();
    // The recordings this station has decoded, shared between the connectors and the
    // engine: one reads a track to put it on a wire, the other reads the same one to
    // work out what a stopping track was holding, and two caches would let them
    // disagree at exactly that moment.
    let tracks = crate::infra::tracks::TrackCache::new(assets.clone());
    let output_mgr = output_mgr
        .with_tracks(tracks.clone())
        .watchable(viewers.clone(), broadcast.clone());
    tasks.push(tokio::spawn(output_mgr.run()));
    engine.set_output(output);
    engine.set_tracks(tracks);

    // And the listening side, which is the same shape: a manager reconciling sockets
    // against a collection. Its viewers land in the same table an output's do, so a
    // browser — or a peer — watches an input with nothing added to either protocol.
    let (input_mgr, input) = crate::infra::connectors::input::InputManager::new(
        node_id,
        engine_handle.clone(),
        net.clone(),
        Some(assets.clone()),
    );
    let input_mgr = input_mgr.watchable(viewers.clone(), broadcast.clone());
    tasks.push(tokio::spawn(input_mgr.run()));
    engine.set_input(input.clone());

    // And the sound. The same shape again: an actor reconciling devices against the
    // `timelines` collection, told about it whenever it changes. Which station plays a
    // timeline is `Timeline::node_id` — or the leader — so every station runs one of
    // these and most of them are quietly playing nothing.
    let audio_prefs = crate::infra::preferences::load().audio;
    let decoded_cap = audio_prefs
        .decoded_cache_gb
        .map_or(crate::infra::audio::decode::DEFAULT_DISK_CAP, |gb| gb as u64 * 1024 * 1024 * 1024);
    let (audio_mgr, audio) = crate::infra::audio::AudioManager::new(
        node_id,
        engine_handle.clone(),
        net.clone(),
        // A station preference, read here rather than in the manager for the reason
        // `[network]` is: preferences are read once by the process, and a station
        // reading its own would overwrite what a caller of `start` asked for.
        audio_prefs,
        Some(assets.clone()),
    );
    // Decoded once per station rather than once per start: see `infra/audio/decode.rs`.
    let audio_mgr = match crate::infra::preferences::decoded_audio_dir() {
        Some(dir) => audio_mgr.with_decoded_dir(dir, decoded_cap),
        None => audio_mgr,
    };
    // And a node's loudspeaker is somewhere a clip can go, reached through the same
    // directory and the same broker the output side drives the nodes' ports through.
    let audio_mgr = audio_mgr.with_nodes(device_directory, device_handle.clone());
    let audio_cache = audio_mgr.cache();
    tasks.push(tokio::spawn(audio_mgr.run()));
    engine.set_audio(audio.clone());

    // The bundle knows what a show with no row yet should be called, and nothing
    // else does. Told before the load, because the load is what seeds the row.
    let mut checkpoint_task: Option<JoinHandle<()>> = None;
    if let Some(bundle) = &bundle {
        engine.set_seed_name(bundle.seed_name());
        // What turns a `versions` row into a file on this station's disk. The read
        // pool rather than the writer's: `VACUUM INTO` reads the whole database, and
        // on the writer's single connection it would stand in front of every commit.
        let (checkpointer, task) =
            showfile::versions::start(bundle.clone(), pool.clone(), engine_handle.clone());
        engine.set_checkpointer(checkpointer);
        // Waited for rather than aborted, and waited for *after* the engine: the
        // engine holds the only handle, so its stopping is what closes the queue, and
        // the checkpointer then finishes the copy it is in the middle of. Aborting
        // instead leaves a half-written snapshot and a `VACUUM INTO` still holding a
        // connection the pool close is about to wait on — which looked like a console
        // that never came back from opening a show.
        checkpoint_task = Some(task);
    }
    engine_handle.0.send(EngineCommand::LoadFromShowfile).await?;
    let engine_task = tokio::spawn(engine.run());

    // The flags survive as a way to seed an empty showfile. Anything already
    // configured wins: a flag should not quietly add a second output every start.
    seed_outputs_from_flags(&engine_handle, node_id, &config).await;

    // A demo, if one was asked for and the show has nothing in it.
    //
    // On a task, and this is not a detail: seeding is a few hundred writes through
    // the engine, and awaiting it here would hold the whole of `start` — including
    // the line that begins serving HTTP. The listener is bound by then, so the port
    // would *accept* and then answer nothing, which is the worst of the three states
    // a console can be in. Seeded beside the server instead, and the rig fills in as
    // it lands.
    if let Some(demo) = config.demo {
        let engine = engine_handle.clone();
        let assets = assets.clone();
        tasks.push(tokio::spawn(async move {
            if let Err(e) = demo::seed_with(&engine, Some(assets), Some(node_id), demo).await {
                warn!("[demo] could not seed {}: {e:#}", demo.id());
            }
        }));
    }

    // The command line into a show that has no plugins at all, so the wing has
    // something to type into in a show made at the venue. See `plugins::builtin`.
    if bundle.is_some() {
        let engine = engine_handle.clone();
        let assets = assets.clone();
        tasks.push(tokio::spawn(async move {
            crate::infra::plugins::builtin::equip(&engine, &assets).await;
        }));
    }

    // Every asset any peer holds, held here too: a spare that has to fetch a scare's
    // sound from the leader the moment the leader dies has nothing to fetch it from.
    if bundle.is_some() {
        tasks.push(tokio::spawn(crate::infra::assets::mirror(
            assets.clone(),
            engine_handle.clone(),
            node_id.0,
        )));
    }

    // A snapshot on this disk that the show has forgotten gets its row put back —
    // the case a restore leaves behind, and the one an operator reaches for when the
    // restore turns out to have been a mistake. On a task, because the reconcile
    // reads the show and there is no reason for the caller to wait for it.
    if let Some(bundle) = bundle.clone() {
        let engine = engine_handle.clone();
        tasks.push(tokio::spawn(async move {
            showfile::versions::reconcile(&bundle, &engine).await;
        }));
    }

    // The show as it comes up: what was saved as its default state, applied by the
    // station that leads it once it is clear nobody is handing a running show over.
    if bundle.is_some() {
        tasks.push(tokio::spawn(crate::infra::default_state::at_start(
            engine_handle.clone(),
            net.clone(),
            node_id,
            config.rejoin,
        )));
    }

    // The console's own checkpoints. Only the leader takes them, for the reason only
    // the leader prunes: two stations saving on different schedules would be twice
    // the versions and none of them anybody's.
    if bundle.is_some() {
        tasks.push(tokio::spawn(autosave(
            engine_handle.clone(),
            sync_handle.clone(),
            node_id,
            pool.clone(),
        )));
    }

    // Every station publishes one row about itself, every couple of seconds, and
    // the latencies it has measured to the peers it is connected to.
    // A peer reaching this station for an asset needs the same host it syncs to,
    // on the HTTP port rather than the sync one.
    let peer_http_addr = format!("{}:{}", sync_addr.ip(), http_addr.port());
    let reporter = StationReporter::new(
        node_id,
        engine_handle.clone(),
        sync_addr,
        peer_http_addr,
        sync_mgr.peer_links(),
        frame_costs,
        // The disk figure is about the volume the show is written to, not the root
        // one: a show that cannot be saved is what it exists to see coming. A console
        // with no show open reports on the volume its shows would go to.
        bundle
            .as_ref()
            .map(|bundle| bundle.path().to_path_buf())
            .or_else(|| shows_dir(&config))
            .unwrap_or_else(std::env::temp_dir),
        net.clone(),
    )
    // Every address this station's broker door is reachable at, so the broker list a
    // leader hands its nodes can name each station on the network the nodes are on.
    .with_broker(config.openhaunt_broker_port)
    .with_wing(wing.clone())
    .with_audio_cache(audio_cache);
    tasks.push(tokio::spawn(reporter.run()));

    // Only the leader prunes: two nodes deleting each other's rows on different
    // schedules is a fight rather than a cleanup.
    let pruner = engine_handle.clone();
    let pruner_sync = sync_handle.clone();
    tasks.push(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(REPORT_INTERVAL * 5);
        loop {
            ticker.tick().await;
            if pruner_sync.leader().await == Some(node_id) {
                prune_stale(&pruner, chrono::Duration::seconds(30)).await;
            }
        }
    }));

    // And the browsers' own rows, swept for the ones that went quiet without hanging
    // up. Not the leader's job and it could not be: a browser is on one station's
    // socket and no other station has ever heard of it.
    tasks.push(tokio::spawn(crate::infra::clients::sweep(clients.clone(), REPORT_INTERVAL * 5)));
    if let Some(wing) = wing.clone() {
        tasks.push(tokio::spawn(wing.run()));
    }

    // The route a hosted MVR-xchange group is served on exists for the life of the
    // process and *answers* only while a manager has claimed it. Built here so both
    // the router and the manager can hold it: a route that came and went with the
    // exchange would mean rebuilding the router when a show is opened, which is not a
    // thing this server does.
    let xchange_registry = crate::infra::interop::xchange::HostRegistry::default();

    let (session_mgr, session_handle) = SessionManager::new(
        node_id,
        config.sync_port,
        http_addr.port(),
        bundle.as_ref().map(|b| b.seed_name().to_string()).unwrap_or_default(),
        engine_handle.clone(),
        sync_handle.clone(),
        net.clone(),
        config.rejoin,
    );
    // MVR-xchange. Built here and not later because the sync manager has to be handed
    // its handle *before* it runs — a peer can arrive with a relayed ask on it at once.
    //
    // Only one station of a session is ever on the exchange's wire, and this manager
    // works out for itself whether it is that one: it reads the show and the session
    // and reconsiders whenever either moves, so nothing here has to know about
    // leadership, and a failover needs no signal of its own.
    let xchange_prefs = crate::infra::preferences::load();
    let (xchange_mgr, xchange_handle) = crate::infra::interop::xchange::XchangeManager::new(
        // Which *machine* is holding the exchange, for a follower's panel to name. Not
        // what the group is told — that is the show's name, because the thing on the
        // wire is the show and not the box under the desk.
        sysinfo::System::host_name().unwrap_or_else(|| "console".to_string()),
        operator_handle.clone(),
        assets.clone(),
        xchange_registry.clone(),
        crate::infra::preferences::xchange_cache_dir(),
        crate::infra::interop::xchange::XchangeLimits {
            allowed: xchange_prefs.mvr_xchange,
            keep: xchange_prefs.mvr_xchange_keep as usize,
            max_file_bytes: xchange_prefs.mvr_xchange_max_file_mb.saturating_mul(1024 * 1024),
        },
        net.clone(),
    );
    let mut xchange_mgr = xchange_mgr;
    xchange_mgr.set_sync(sync_handle.clone());
    sync_mgr.exchanging(xchange_handle.clone());

    // If the leader disappears and this node wins the election, the session layer
    // has to start advertising so newcomers find the show here.
    sync_mgr.on_promotion(session_mgr.promotion_sender());
    tasks.push(tokio::spawn(sync_mgr.run()));
    tasks.push(tokio::spawn(xchange_mgr.run()));
    let session_task = tokio::spawn(session_mgr.run());

    // Plugins come up last of the managers: they see a station that already
    // plays back and syncs, which is also the state a hot reload lands in.
    let plugin_rpc_deps = crate::api::rpcs::LocalRpcDeps {
            session: session_handle.clone(),
            devices: device_handle.clone(),
            engine: operator_handle.clone(),
            log: config.log.clone(),
            log_watchers: log_watchers.clone(),
            sync: Some(sync_handle.clone()),
            // A plugin has no browser behind it, so it cannot watch a peer's log
            // "while it is looking" — there is nothing to stop looking. Which is
            // also why carrying the client registry here costs nothing: reporting
            // needs a caller, and this one never has any.
            caller: None,
            acting_for: None,
            clients: Some(clients.clone()),
            node_id,
            // A plugin can ask what a wire is carrying the same way a browser can —
            // but not "while it is looking", having nothing to stop looking with,
            // which is what the missing `caller` above already says.
            viewers: viewers.clone(),
            // And it can grab off a wire the same way, being on the station that
            // holds the socket by construction.
            input: Some(input.clone()),
            audio: Some(audio.clone()),
            // A plugin has no socket either, so there is nothing to count for one.
            ws_registry: None,
            shows: shows.clone(),
            // A plugin can drive the exchange like anything else that can call an
            // RPC — and, having no browser, writes as the default user, which is
            // what the missing `caller` above already says about it.
            xchange: Some(xchange_handle.clone()),
            // The wing's map is readable from anywhere; claiming it needs a page.
            wing: wing.clone(),
    };
    let (plugin_mgr, plugin_handle) = PluginManager::new(
        plugin_handle_engine.clone(),
        broadcast.clone(),
        plugin_rpc_deps.clone(),
        config.plugin_dirs.clone(),
        // Where a carried bundle's bytes live.
        Some(assets.clone()),
        config.plugin_data.clone(),
        node_id,
    );
    tasks.push(tokio::spawn(plugin_mgr.run()));
    // The whole wing is run by this station rather than a page
    // (`infra/wing_control/`): an operator's, so its writes queue with a person's, and
    // the command line through the plugins like the panel's.
    if let (Some(station), Some(handle)) = (wing.clone(), config.wing.clone()) {
        tasks.push(tokio::spawn(crate::infra::wing_control::run(
            station,
            handle,
            operator_handle.clone(),
            wing_output.clone(),
            plugin_handle.clone(),
            broadcast.clone(),
        )));
    }
    let plugin_handle_for_running = plugin_handle.clone();
    let sync_handle_for_running = sync_handle.clone();
    let session_handle_for_running = session_handle.clone();

    let state = AppState {
        engine: operator_handle.clone(),
        assets: assets.clone(),
        sync: sync_handle,
        session: session_handle,
        devices: device_handle.clone(),
        plugins: plugin_handle,
        // Built even where nobody has a login: it costs a client with an empty cookie
        // jar, and asking it anything without one answers "set a login" rather than
        // going anywhere.
        share: crate::infra::interop::share::ShareHandle::new(),
        node_id,
        ws_registry: SubscriptionRegistry::default(),
        broadcast: broadcast.clone(),
        log_watchers: log_watchers.clone(),
        viewers: viewers.clone(),
        input: Some(input.clone()),
        audio: Some(audio.clone()),
        clients: clients.clone(),
        config: config.clone(),
        shows: shows.clone(),
        stopping: stopping_rx,
        http_port: http_addr.port(),
        xchange: xchange_handle.clone(),
        xchange_hosting: xchange_registry.clone(),
        wing: wing.clone(),
    };

    // The log to the browsers: gathered for a moment, then pushed as one `Update`.
    //
    // Straight onto the update broadcast rather than through the engine, because a
    // log line is not show state — putting it through the actor would queue
    // diagnostics behind whatever the console is busy with, which is exactly when
    // somebody is reading them. It rides the existing `Update` message, so no
    // protocol shape was added and a browser subscribes to `logs` the way it
    // subscribes to `devices`.
    if let Some(log) = config.log.clone() {
        let broadcast = broadcast.clone();
        tasks.push(tokio::spawn(async move {
            let mut lines = log.subscribe();
            let mut tick =
                tokio::time::interval(std::time::Duration::from_millis(logging::COALESCE_MS));
            let mut pending: Vec<pult_schema::ws::LogLine> = Vec::new();
            loop {
                tokio::select! {
                    line = lines.recv() => match line {
                        Ok(line) => pending.push(line),
                        // A reader that fell behind says so by the jump in `seq`,
                        // which the panel shows as a count of what it missed.
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    },
                    _ = tick.tick(), if !pending.is_empty() => {
                        let batch = std::mem::take(&mut pending);
                        let path = vec![pult_schema::path::PathSegment::Key("logs".into())];
                        if let Ok(value) = serde_json::to_value(batch) {
                            // Nobody subscribed is nobody sent to: a browser with the
                            // panel closed costs nothing, which is what keeps task
                            // 44's "no updates during a fade" true.
                            let _ = broadcast.0.send((path, value));
                        }
                    }
                }
            }
        }));
    }

    let app = Router::new()
        .route("/ws", get(ws_handler))
        // A timeline's sound, for a page listening while somebody programs. Under `/ws`
        // so the dev proxy carries it with nothing added; see `api/ws/monitor.rs`.
        .route("/ws/monitor", get(crate::api::ws::monitor::monitor_handler))
        // A hosted MVR-xchange group, on the port that already serves the page — so
        // the address to hand somebody is the one they use to reach this console.
        // Refuses unless the exchange is actually hosting; see `xchange::ws`.
        .route("/mvrxchange", get(crate::api::rest::mvrxchange))
        .merge(crate::api::rest::routes())
        .merge(crate::api::rest::config_routes())
        .merge(crate::infra::plugins::asset_routes())
        // The console itself, last, so `/ws` and `/assets` are matched first and
        // every other path falls through to the single-page app.
        .fallback(crate::api::spa::handler)
        .layer(CorsLayer::permissive())
        .with_state(state);

    if !crate::api::spa::is_built() {
        warn!("[http] no frontend in this binary; run `npm --prefix frontend run build`");
    }
    info!("pult-backend listening on {http_addr}");
    let serve = tokio::spawn(async move {
        match loopback {
            Some(loopback) => {
                let local = app.clone();
                tokio::try_join!(
                    async { axum::serve(listener, app).await },
                    async { axum::serve(loopback, local).await },
                )?;
            }
            None => axum::serve(listener, app).await?,
        }
        Ok(())
    });

    Ok(Running {
        http_addr,
        sync_addr,
        node_id,
        engine: engine_handle,
        plugins: plugin_handle_for_running,
        sync: sync_handle_for_running,
        log: config.log.clone(),
        log_watchers,
        viewers,
        input: Some(input),
        audio: Some(audio),
        rpc: plugin_rpc_deps,
        updates: broadcast,
        serve,
        xchange: xchange_handle,
        devices: device_handle,
        bundle,
        shows,
        stopping,
        switch: switch_rx,
        tasks,
        asked_to_stop: [Some(engine_task), checkpoint_task, Some(session_task)]
            .into_iter()
            .flatten()
            .collect(),
        pools,
        devices_mdns,
        session: session_handle_for_running,
    })
}

/// Take a version every so often, if anything has changed since the last one.
///
/// *If anything has changed* is the whole of the rule, and it is read off the oplog's
/// head rather than off a dirty flag: a console left running overnight on a show
/// nobody is touching must not accumulate a version an hour, and a console being
/// programmed must not miss one because the change was somebody else's.
async fn autosave(
    engine: EngineHandle,
    sync: crate::infra::sync::SyncHandle,
    node_id: NodeId,
    pool: Arc<sqlx::SqlitePool>,
) {
    use pult_schema::{lifecycle::Lifecycle, path::PathSegment, types::Version};

    let prefs = infra::preferences::load();
    if prefs.autosave_minutes == 0 {
        return;
    }
    let every = std::time::Duration::from_secs(prefs.autosave_minutes as u64 * 60);
    let keep = prefs.autosave_keep as usize;
    let mut ticker = tokio::time::interval(every);
    // The first tick is immediate, and a version of a show nobody has touched yet is
    // a version of nothing.
    ticker.tick().await;
    let mut last_seen: Option<String> = None;

    loop {
        ticker.tick().await;
        if sync.leader().await != Some(node_id) {
            continue;
        }
        let newest = showfile::oplog::newest(&pool).await.unwrap_or(None);
        if newest.is_none() || newest == last_seen {
            continue;
        }
        last_seen = newest;

        let path = vec![
            PathSegment::Key("versions".into()),
            PathSegment::Key("__checkpoint".into()),
        ];
        if let Err(e) = engine
            .set(path, Lifecycle::Persisted, serde_json::json!({ "automatic": true }))
            .await
        {
            warn!("[versions] could not autosave: {e}");
            continue;
        }

        // And trim the rolling window. Only the automatic ones: an operator's own
        // saves are theirs, and a console that quietly dropped one would be a console
        // nobody could trust a checkpoint to.
        let versions: Vec<Version> = engine
            .get(vec![PathSegment::Key("versions".into())])
            .await
            .ok()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let mut automatic: Vec<&Version> =
            versions.iter().filter(|version| version.automatic).collect();
        automatic.sort_by_key(|version| version.created_at);
        let too_many = automatic.len().saturating_sub(keep);
        for version in automatic.into_iter().take(too_many) {
            let path = vec![
                PathSegment::Key("versions".into()),
                PathSegment::Id(version.id),
                PathSegment::Key("__delete".into()),
            ];
            if let Err(e) = engine.set(path, Lifecycle::Persisted, serde_json::Value::Null).await {
                warn!("[versions] could not drop an old autosave: {e}");
            }
        }
    }
}

/// Where this console keeps the shows nobody gave it a path for.
///
/// Three layers, most specific winning: what the caller was told, the station's own
/// preference, then the platform's data directory. The directory is made if it is not
/// there, and a console that cannot make it simply has nowhere to list — which the
/// welcome screen says, rather than refusing to come up.
pub fn shows_dir(config: &Config) -> Option<std::path::PathBuf> {
    let named = config
        .shows_dir
        .clone()
        .or_else(|| infra::preferences::load().shows_dir)
        .or_else(showfile::bundle::default_shows_dir)?;
    showfile::bundle::ensure_dir(&named)
}

/// Turn the `--artnet` / `--sacn` seeds into `outputs` entries, but only on a show
/// that has none. Once outputs are show data, a flag is a convenience for the
/// first run and a bug on every run after it.
async fn seed_outputs_from_flags(engine: &EngineHandle, node_id: NodeId, config: &Config) {
    use pult_schema::{
        lifecycle::Lifecycle,
        path::PathSegment,
        types::output::{OutputConfig, OutputKind},
    };

    if config.artnet.is_empty() && config.sacn.is_none() {
        return;
    }
    let existing = engine
        .get(vec![PathSegment::Key("outputs".into())])
        .await
        .ok()
        .and_then(|v| v.as_array().map(|a| a.len()))
        .unwrap_or(0);
    if existing > 0 {
        warn!("[output] this show already has outputs; ignoring the command line");
        return;
    }

    let mut seeds: Vec<OutputConfig> = Vec::new();
    for target in &config.artnet {
        seeds.push(OutputConfig {
            id: Uuid::new_v4(),
            name: format!("Art-Net {target}"),
            kind: OutputKind::Artnet,
            target: Some(target.to_string()),
            universes: vec![],
            enabled: true,
            node_id: Some(node_id),
            interfaces: Default::default(),
            priority: Default::default(),
        });
    }
    if let Some(target) = config.sacn {
        seeds.push(OutputConfig {
            id: Uuid::new_v4(),
            name: match target {
                Some(addr) => format!("sACN {addr}"),
                None => "sACN".to_string(),
            },
            kind: OutputKind::Sacn,
            target: target.map(|addr| addr.to_string()),
            universes: vec![],
            enabled: true,
            node_id: Some(node_id),
            interfaces: Default::default(),
            priority: Default::default(),
        });
    }

    for seed in seeds {
        info!("[output] seeding {} from the command line", seed.name);
        let path = vec![
            PathSegment::Key("outputs".into()),
            PathSegment::Key("__create".into()),
        ];
        let value = serde_json::to_value(&seed).unwrap_or_default();
        if let Err(e) = engine.set(path, Lifecycle::Persisted, value).await {
            warn!("[output] could not seed {}: {e}", seed.name);
        }
    }
}
