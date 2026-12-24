# Roadmap

State of the system, what has been built, and what to work on next. Reconstructed from the code on 2026-08-25, then reconciled against [SPEC.md](SPEC.md).

The spec is the product. This is the build order for getting there, and the gap is still wide: what exists is a synchronized show-state engine with cues, playback, output, and an event system. The spec's 3D programmer, geometric selections, phasers, and waveform timecode are all still ahead.

## Where the system stands

| Layer | State |
|---|---|
| `pult-schema` + `pult-macros` | Working. The derive macro generates entity meta, patch/create types, accessors, and SQL. All 30 workspace tests live here. |
| `pult-codegen` | Working and idempotent. TypeScript types, the `data.ts` proxy, and the SQL migration all come from the `EntityMeta` and `CommandRegistration` inventories. |
| Showfile (SQLite) | Working. Load and save are registry-driven and enumerate no entity types. |
| WebSocket API | Working. Path-pattern subscribe, set, call, and broadcast fan-out. |
| Session discovery | Working. mDNS advertise and browse, create, join, leave. |
| Peer sync | Works and converges. Handshake, bidirectional catch-up from the oplog, live fan-out, heartbeat liveness and latency, vector-clock conflict resolution, and leader failover. Stations publish themselves and are visible in the UI, with what each machine and each link is costing since task 49. |
| Frontend | Working for show, session, sequences, cues, patch, the programmer, effects and speed masters. Since task 68 the programming loop has a whole: a fixture sheet that colors every cell by which layer is driving it, a cue sheet that is the editor of one sequence, Store / Update / Clear as verbs with a keymap, presets in a pool, and Setup as a full-screen mode rather than nine panels competing for tiles. A tiled workspace of resizable panels replaced the sidebar and tabs; layouts are saved in the showfile. Panels that can change the show open read-only behind an Edit toggle and are sized for a finger. The typed proxy runs end to end. Vitest covers the pure helpers; components are untested. Since task 49 a page also reports what it is itself costing — frame rate, evaluator time, clock offset — which the System panel shows beside every station's. |
| Playback engine | Working, and no longer a tick. Playback decides *what is driving* each parameter — fades and effects anchored on the cue's `went_at` — and publishes the descriptions; nothing stores what they are worth. A pass happens when the show changes, so a fade in progress costs the engine nothing. Since task 59 a fade has a shape as well as a length, asked for in the same three steps the times are — the capture, the cue, then the show's own default per group of parameter. |
| Output plugins | Working for Art-Net, sACN, and OpenHaunt nodes, several at once. Each holds the last patch it was pushed and draws its own frames out of it at its protocol's rate, evaluating rather than being handed values. Configured from the `outputs` collection and editable while the show is up, with per-output status and per-connector frame cost in the UI. Since task 57 an output's universe list is a routing it obeys — and obeys before it evaluates — so a rig can be split across two interfaces and each carries and costs its own half. Flags only seed an empty showfile. |
| Stage view | Working. A ground plan is uploaded, calibrated against something of known length, and fixtures are dragged onto it — then the same rig in 3D from front of house, beams and all. Since task 47 it draws the *drawing* too: trusses and objects out of an MVR, from their own meshes, with a Layers panel to show and hide parts of it. Every beam is still one cone at one angle; the geometry and the beam angle a GDTF import brings are stored and not yet drawn. Nothing can be moved or placed in either view yet. Since task 60 the camera has five places to go — front, plan, section, three-quarter and whatever is selected — framed from the rig's own bounding box. |
| Rig interchange | Working. MVR in and out: fixtures with their positions, trusses and objects with their meshes, layers and classes, all keyed by the uuid the file uses so a re-import updates the rig rather than doubling it. A fixture's place is a transform with a signed scale, relative to whatever it hangs off. What an import no longer mentions is reported, never deleted. Since task 63 the same scene also moves over the network as MVR-xchange, in both modes of the specification, with one exchange client per show hosted by whichever station is leading — untried against other people's software. |
| Fixture definitions | Working. GDTF in and out, with modes, breaks, wheels, emitters, physical data and the geometry tree; the archive is kept whole and exports byte for byte. The GDTF Share is searchable and importable behind a station credential. A type the console derived from a node or somebody typed in is unchanged and still has an implicit mode. |
| Flows | Working. The spec's node graph, evaluated as a graph: sources, conditions, boolean logic, delays and actions, with live state on every node. Replaced `triggers`. |
| Devices / events | Working. OpenHaunt nodes are discovered over mDNS and adopted as fixtures; their inputs land in `sensed_values`; flows turn those into cues. A port that says it can trace a shape is handed one descriptor instead of forty messages a second. Tested end to end against `tools/openhaunt-node-sim` and, since task 22, against real firmware on an ESP32. |
| WASM plugins | Working. wasmtime component runtime with a WIT contract, permissions, hot reload, plugin-to-plugin calls and runtime introspection of the schema registries. Two reference plugins in `plugins/`: a command line (grammar built from introspection, console panel with completion and spans) and natural-language control (an LLM over the plugin's own gated HTTP, executing through the command line). Plugin UI is built-in surfaces or plugin-shipped web components. `docs/PLUGINS.md` is the author guide. |
| 3D programmer | Working in outline. A shared programmer buffer beats playback, and pan and tilt are puppeteered by grabbing a ring, an arc, or the beam spot on the floor — in the rig and on the plan. Effects are in, and a selection is a question about the rig rather than a list. Since task 68 a cue can hold a *reference* as well as a number: editing a preset moves the cues that are standing, and deleting one cascades nothing. Blind, highlight and fan are still to come. |
| Selection | Working as a query over the rig: by type, name, sphere, box or the spec's radial cone, built up by adding, narrowing and removing, and ordered along an axis or outwards from a point. Re-evaluated as the rig changes, so a fixture patched under a live selection joins it, and read against a *world* position, so a light on a truss is where the truss put it. Saved as groups since task 30. |
| Effects | Working. One primitive covers a shape and a step list, running from the programmer or a cue, at its own rate or a speed master's. Rendered identically on every station from replicated state, and handed to a node that can trace it for itself. No amplitude fade into one yet. |
| Undo / history | Working, per person and across their clients, and by gesture rather than by write — one drag is one Ctrl-Z. The oplog carries the author, the previous value and what an operation reverses, so undo is a query over it rather than a stack — which is what lets a tablet take back what the desk did. A History panel shows what everyone changed. Nothing prunes the log. |
| Paperwork | Working. A show carries six A3 sheets — plan, rig, sections, a labeled fixtures plan, patch, and loading and power — composed into one drawing model and rendered twice, to SVG for the preview and to PDF for the file. Vector viewports carry a snapped scale, a scale bar and de-collided labels with leaders; picture viewports are the rig renderer offscreen at 300 dpi and print NTS. Tables come from the station's own `paperwork.tables`, so what the rig weighs is a question a plugin can ask, and no total is printed without saying what it could not account for. Tables also come out as CSV. A sheet is laid out on the sheet: blocks are dragged and resized on the preview, and what one is is edited beside it. |
| Timecode | Working. A `timelines` collection carries events, markers and takes against a position; the transport is a replicated anchor, so every station and every browser reads the same playhead without anything ticking. Only the leader fires, and an event becomes an ordinary Go anchored where it fell. DMX input is in — sACN and Art-Net, merged by priority then HTP — and what arrives is decoded *through the patch*, so a grab and a recording are values rather than bytes. A recording is a `Driving` layer over playback and under the programmer, codec in `pult-render` and compiled twice. The audio half is in too: one station plays the file and the *audio callback's* clock is the reference, the waveform is an asset the panel draws, beats and downbeats come from Beat This! through `rten`, a grid drives a speed master, and LTC is chased with a ±2% varispeed. MTC waits for control-transports, which is what opens a MIDI port. |
| Distribution | Working. The frontend is built into the binaries that serve it, the console and the simulator each have a Tauri desktop app, and tagging builds all four for Linux x86_64 and aarch64, macOS arm64 and Windows. Nothing is signed and nothing auto-updates. |

## Task list

Ordered. Each task is meant to end in its own commit with tests passing.

### 1. Cover the engine with tests (done)

Nothing outside `pult-schema` had a single test. The path dispatch and lifecycle routing in `ShowEngine::apply_set` is the most intricate code in the backend and the least protected, and task 2 rewrites it. Write the tests first so the rewrite has something to fail against.

Covers set, get, create, delete, command dispatch, LOCAL vs SYNCED vs PERSISTED routing, ordering, broadcasts, the snapshot round trip, and peer operations.

Writing them found a bug: deleting a sequence or a fixture silently did nothing and reported success, because the generic field-patch arm in `apply_set` came before the `__delete` arm and serde dropped `"__delete"` as an unknown field.

### 2. Drive engine dispatch from the registry (done)

Was the most important task. `CLAUDE.md` promises that adding an entity collection means editing `ShowState` and nothing else. `engine/mod.rs` breaks that promise in four places:

- `ShowState::get_by_path` hand-matches every collection key
- `ShowEngine::apply_set` has per-entity arms for patch, `__create`, and `__delete`
- `ShowEngine::apply_entity_result` matches on the entity key again
- `ShowState::FRONTEND_PATHS` is a hand-kept list

The drift is already visible. `FixtureType` has a `#[pult(table = "fixture_types")]` and a full schema, but the backend never mentions it. It is not in `ShowState`, never loads, and no path reaches it. It exists only as a TypeScript file.

`ShowState` now holds entities as JSON keyed by table and routes every read and write through `EntityMeta`. No entity type is named in `engine/mod.rs`, and `FixtureType` works with no code written for it.

Two more breaks of the same rule turned up and are fixed. Accessor path keys were camelCase while the wire is snake_case, so every field write through the Rust accessor API silently did nothing. And `ShowDataRoot`'s collection accessors were hand-written, listed three of the five tables, and pointed `fixture_types` at a table that has never existed.

One thing left open, worth doing, not blocking:

- Commands do not write to SQLite. That is right for `go_next`, which moves SYNCED playback state and should not touch the disk on every Go press, but a command that changes a PERSISTED field would not survive a restart.

### 3. Playback engine (done)

`model::playback` fades captures into `Fixture::live_values`, marks the played cue active, and fires `FollowAfter` cues. It is a pure state machine driven by the engine's own tick, so its tests run a four-second fade in microseconds.

`Timecode` follows still did nothing, and task 66 removed the variant rather than implementing it: a position written on a cue is a clock the cue cannot see, and the same fact written as a `timelines` event is a list an operator can read and drag. The wait was right — what replaced it could not have been designed from here.

`Show::is_running` is still unused. Its meaning is a product decision, not a code one.

### 4. Output plugin layer (done for Art-Net)

The spec is explicit that this is a plugin layer, not a DMX-shaped core: output plugins translate high-level data into whatever protocol a fixture speaks, DMX among them, and network-based communication is preferred over DMX-centric workflows.

So the first piece is the trait and the registry, not Art-Net. An output plugin takes fixture state and a `FixtureType`, and emits protocol frames. Art-Net is then the first implementation of it, mapping `live_values` through `FixtureType::parameters` to channels at 40 Hz. sACN after that.

`OutputPlugin` and `OutputManager` are in place, `connectors::dmx` renders fixtures and their types into universes, and `connectors::artnet` puts ArtDmx on the wire. Art-Net skips universes whose 512 bytes have not changed and refreshes every 800 ms, so an idle rig stays off the network.

sACN followed in task 11, as predicted: `connectors::sacn` is one file beside `artnet.rs`, and the dedup and refresh bookkeeping both protocols need moved into `connectors::dmx` rather than being written twice.

Still to do here:

- The spec wants fixtures to preload upcoming playback data, which means handing a plugin a description of what is coming rather than only the current frame. Nothing here does that yet.

### 5. Fixture and patch UI (done)

Fixture types with their parameters, and a fixture table with name, type, universe, address, position, and live values. New fixtures land at the next free address, and channel overlaps within a universe are highlighted.

`Fixture::position` went in at the same time, which also turned up two things worth knowing: an added column needed a migration path for existing showfiles, and reading an optional column panicked on NULL. Both fixed.

Left open here:

- ~~`subscribeDeep` re-fetches a whole collection on any change beneath it.~~ Done in `caed1bc`: an update names the path that changed, so the local copy is patched rather than re-read, and only a cold start or an entity the client has never seen costs a round trip. What was left after that was not the network but the work done per delivery — `clashingFixtures` compared every fixture against every other one, on every tick of every fade. It sweeps per universe now: a 500-fixture rig went from 32 ms to 0.9 ms per second of ticks, and stopped growing quadratically.
- Position can only be set to the origin from the UI. Editing coordinates, and the axial form, wait for the 3D view.

### 6. Sync catch-up and conflict handling (done)

Peer identity in `HelloAck`, heartbeat liveness with a 16-second timeout, vector-clock conflict resolution, catch-up from the oplog in both directions, and leader failover. Twenty-three tests run real nodes over real TCP.

Leader election needs no messages: the leader publishes the membership, and every survivor removes the lost node from the same list and picks the lowest remaining id. Lowest id rather than freshest state, because catch-up runs both ways on connect, so whoever leads ends up with everything either side had.

One bug found later, worth writing down because it cost an afternoon and looked like something else entirely. `read_frame` reads a length and then a body, which makes it not cancel-safe, and it sat directly in `run_peer_loop`'s `select!`. When a heartbeat tick won that race the half-finished read was dropped, the bytes it had already taken went with it, and every frame after that landed at the wrong offset — so the connection died and never came back. Rare, load-dependent, and indistinguishable from flaky tests. Reading now happens in its own task and the loop selects on a channel, which is cancel-safe.

Two latent deadlocks turned up while chasing it, both the same shape: a bounded channel awaited from inside the loop that drains it. Dialling a peer no longer runs its handshake inside the event loop, and `fan_out` no longer waits for a peer's outbox. A peer whose outbox fills is now dropped rather than waited for — it reconnects and catches up from the oplog, which is better than the alternative of quietly not sending it a write.

What this does not do:

- The election assumes every survivor received the same membership list. A node that joined and never heard a membership update, or one partitioned from the rest, can pick differently. Real partition tolerance means a consensus protocol, which is a design decision rather than a coding one.
- Followers do not automatically reconnect to the new leader. They find it again through mDNS once it advertises, which is a delay rather than a break.
- The oplog is never pruned. It grows for the life of a showfile.

### 7. Housekeeping (done)

`cargo build --workspace` and `npm run check` are both at zero warnings, so a new one is visible rather than buried. `crates/pult-schema/bindings/` is untracked now.

The one exception is ts-rs printing `failed to parse serde attribute` for the generated Patch structs' `skip_serializing_if`. That is inside ts-rs.

### 8. WASM plugins (done)

Nothing else depends on it, and the plugin API should be designed against a system that already plays back cues and drives output.

That deferral paid for itself. The API landed as one WIT package (`wit/pult-plugin.wit`, wasmtime 48 + wasm32-wasip2 components) with JSON on every edge, so no entity type appears in the contract — a plugin learns the schema from introspection host functions that serve the `EntityMeta` and `CommandRegistration` inventories at runtime, plus a station-RPC table that `handle_local_call` was refactored into (`api/rpcs.rs`) so those six calls stopped being invisible. `PluginManager` mirrors `OutputManager`: an actor, per-plugin instance actors under it, LOCAL `plugins` state telling every frontend what runs. Manifest permissions gate everything — data access, commands, an outbound-HTTP host allowlist enforced in the host's `send_request`, env passthrough by name. Epoch interruption traps a guest that runs five seconds; a changed file reloads its plugin while the show is up, which is the node-sim's stop-and-start-fresh applied to plugins.

Two rules fell out of debugging rather than design. The manager never awaits guest code — a dependency's `init` calling back through the manager deadlocked the first version; now instances init on their own tasks, readiness is a message, and calls to a still-loading dependency queue in its mailbox, which makes mailbox creation order the whole of load sequencing. And plugin writes carry the caller's identity: the surface context's user attributes every write of a call, gathered under one gesture, so a CLI command that fans over a selection is one Ctrl-Z.

Plugin UI is both ways at once: *surfaces* the console draws (a command-line panel, a one-line bar — the plugin implements `surface.exec`/`complete`/`help`, pure Rust, spans and completions included) and *web components* the plugin ships as JavaScript served from its directory. Panel ids are `plugin:<id>:<panel>`, so saved layouts survive a missing plugin the way they survive an unknown panel.

The reference plugins double as the examples: `plugins/command-line` derives its entire grammar from introspection (and reimplements the frontend's derived programmer-entry id, pinned in both test suites so the two FNV implementations can only drift loudly); `plugins/natural-language-control` depends on it, fetches its grammar for the prompt, and runs whatever the model answers back through it — the command line is the safety boundary, and the model gets no other hands. `scripts/build-plugins.sh` builds the separate `plugins/` workspace; `scripts/demo.sh --plugins` loads everything; `docs/PLUGINS.md` teaches it.

Left open: no resource limits beyond the epoch deadline (memory is unbounded), plugins are not release artifacts, and the `is_public` flag on commands still has no reader.

### 9. Output configuration in the web UI (done)

Outputs are `--artnet` flags read once at startup. Nothing in the data model knows an output exists, so an operator cannot see where the show is going, let alone change it without restarting the backend.

Add a PERSISTED `outputs` collection — `OutputConfig { id, name, kind: Artnet | Sacn | OpenHaunt, target, universes, enabled, node_id: Option<NodeId> }` — and build the `OutputManager`'s plugins from it instead of from the command line. `OutputManager` then has to add and remove plugins when the collection changes, which it cannot do today: it takes its `Vec<Box<dyn OutputPlugin>>` once at construction. The flag stays, as a way to seed one output into an empty showfile.

An *Outputs* tab lists them, adds them, and enables or disables them, with per-plugin LOCAL status beside each: last send, frames per second, error count. That status is the reason to do this at all — right now a mistyped Art-Net address is silent.

`node_id` says which station runs the plugin. It is the first ownership concept in the system, and what task 10 displays.

sACN is not part of this. It lands earlier, in task 11, as a sibling of `artnet.rs`.

All of that is in. `OutputManager` reconciles against the collection rather than taking its plugins once, so an output can be re-addressed while the show is up — and it keeps the socket when only the name changed, because rebuilding it resets the dedup cache and puts a redundant frame on the wire for a label edit. Status is LOCAL and measured over a one-second window; `interval` fires immediately, which the first version divided by, reporting a thousand frames a second.

`node_id` turned out to matter immediately rather than in task 10. `outputs` is PERSISTED, so it replicates — and without an owner every station would send the same universes, which is two copies on the wire. The UI fills in the local station and *Every station* is a deliberate choice.

The flags stay as a way to seed an empty showfile, and refuse to add anything to a show that already has outputs.

Left open: nothing decides what happens to an output whose station leaves the session. It simply stops, which is right for a duplicate and wrong for the only path to the rig. That belongs with task 10's partitioning question rather than here.

### 10. Station view (done)

What exists today is thinner than it looks:

- ~~`NodeId` is generated fresh on every process start.~~ Done, and not optional once task 9 landed: an output names the station that sends it, so a fresh id per start meant a saved output belonged to nobody and silently stopped sending. `infra::identity` records it beside the showfile — beside rather than inside, because copying a showfile must not clone a station's identity.
- `SyncManager` knows its `members` and `peers`, but they are reachable only through test-only commands. Nothing publishes them.
- Heartbeats go out every 5 s with a 16 s timeout, and the ack carries a `seq` that is never matched against a send time. Liveness is known; latency is not.
- There are no system stats of any kind.
- Every node computes every fixture. `playback_tick` runs the same fades everywhere, which is what makes output deterministic without extra messages, and also means "which node drives what" has no answer yet.

Add a SYNCED `stations` collection that each node publishes about itself — `Station { node_id, hostname, is_leader, sync_addr, cpu_percent, mem_used, mem_total, uptime_s, output_plugins, computes_fixtures, last_seen }`, refreshed every couple of seconds via `sysinfo`. Round-trip time comes from matching `Heartbeat { seq }` to `HeartbeatAck { seq }` in `infra/sync/peer.rs`, published as a LOCAL `peers` list by the node that measured it, because latency is a property of a link rather than of a station. And persist `NodeId` in the showfile so a station keeps its identity across restarts.

A *Stations* tab then shows who leads, what the latency to each peer is, cpu and memory per node, which output plugins run where, and which fixtures each node computes.

That last column is honest but dull for now: every node computes every fixture, so it is all-or-nothing until parameter computation is partitioned. Partitioning it is the follow-up — the interesting version is a node driving only the fixtures on the outputs it owns, with a defined answer for what happens when that node drops out.

All of that is in. `Station` is SYNCED, and each node writes only its own row, so the collection converges with nobody arbitrating it: a station is the only authority on its own memory usage. It is reported as `computes_fixtures` over `total_fixtures` rather than a flag, so the number already says something true and will say something more interesting once the work is split.

Latency is LOCAL, not SYNCED, and that turned out to be the right call for a reason worth recording: measured across a two-node session the same link read 0.22 ms from one end and 0.33 ms from the other. They are two different paths. A single shared number would have been an average of two things nobody asked about.

Pruning is the leader's job alone — two nodes deleting each other's rows on different schedules is a fight rather than a cleanup. A station goes gray in the UI after three missed reports and its row is removed after thirty seconds of silence.

Persisting `NodeId` came first and separately, because task 9 had already made it urgent: an output names the station that sends it, and a fresh id per start meant a saved output belonged to nobody and silently stopped sending.

Left open: nothing partitions fixture computation, so the fixture column is all-or-nothing; and a station's row says what it is doing rather than what it should be doing, so there is still no answer for an output whose station has left.

### 11. OpenHaunt nodes and the event system (done)

Covers the spec's *Event-Based Control & Automation*: sensors and switches drive playback, and the console drives things that are not lights.

[OpenHaunt/node](https://github.com/OpenHaunt/node) is a PoE-powered modular I/O node — one carrier, one plug-in module — advertising itself over mDNS as `_openhaunt._tcp.local` with an HTTP/JSON control API and MQTT for events. Its guiding principle is that a node is discovered, not configured. There is no firmware yet, so this is built against the written protocol, and what the-pult assumes gets fed back into those docs.

What this delivers:

- Discovery. Nodes appear in a *Devices* panel with their module type, capabilities, and a mains warning where the descriptor says the module switches mains. Adopting one creates a fixture.
- Fixtures that are not DMX. `Fixture::universe`/`dmx_address` become `FixtureAddress::{ Dmx, OpenHaunt }`, and `ParameterDefinition` gains a direction and a binding, so a parameter can be an *input* on a *port* rather than an output on a DMX channel. A contact closure and a temperature reading are then ordinary fixture parameters in `live_values`, replicated like everything else.
- An MQTT broker embedded in the leader (rumqttd). On adoption the-pult POSTs its own broker address to the node, so nothing external has to be installed and the "discovered, not configured" principle holds. Only the leader drives devices, gated the same way `GoNext` already is.
- Input to trigger to cue. A PERSISTED `triggers` collection with a source, a condition, an action and a delay, evaluated by a pure state machine in the engine's own tick next to playback.
- Output to relays, LED strips, and OLED displays through an `OpenHauntOutput` plugin, plus sACN unicast for the DMX gateway module — which is task 4's remaining sACN work, done here because the gateway needs it.
- `tools/openhaunt-node-sim`, a simulator implementing the node side of the protocol, so the whole path is covered by tests without hardware on the bench.

All of that is in. `FixtureAddress` and `ParameterDirection`/`ParameterBinding` went in first, with the two migration paths they needed — a hand-written `Deserialize` for the JSON column and `showfile::upgrades` for the real ones. `DeviceManager` browses, adopts, and drives; `SetLiveValue` merges an input inside the engine actor and replicates it; `model::triggers` evaluates the rules in the engine's own tick beside playback.

**A node describes itself, and this console carries no module catalog.** The first cut of this had a table in `types::openhaunt` from module id to fixture type, which meant a node newer than the console — or anybody else's module — was a thing the console had to be taught. That is backwards from the principle the project shares with [SHIFTY](https://github.com/oshifty/vision): only the device knows what it is and how it is best controlled. So `GET /api/v1/info` carries a `ports` list in E1.73 UDR's vocabulary — `access`, `dataType`, `unit`, `minimum`/`maximum`/`default`, plus a small `class` hint — and `openhaunt::fixture_type_from` turns that into a fixture type at adoption. A `class` the console recognizes becomes the kind it has semantics for; anything else becomes `ParameterKind::Named`, so a device can declare a parameter nobody here has a word for and it still patches, still programs, still stores into a cue. A node that describes nothing is refused rather than guessed at, and the fixture type's id is derived from the description, so two identical modules share one type and firmware that changes its ports gets a fresh one instead of silently mismatching.

What it leaves open:

- ~~The node-graph UI.~~ Task 12.
- Per-pixel WS2812. A strip is one color and one brightness.
- OSC and MIDI as trigger sources. `TriggerSource` is an enum with one variant so they can be added beside `Parameter` without touching anything else.
- RDM, which the gateway module's `caps` advertises and nothing here uses.
- A running fade and a `SetParameter` trigger writing the same key: last writer wins, and it is the fade, because it writes on every tick. Documented rather than solved — deciding what *should* happen is a product question.
- The broker is started once per process and never stopped. A node adopted by a previous leader is re-configured on promotion, but a follower keeps a broker it started while it was leading.

Assumptions made about the protocol, to be fed back into the OpenHaunt docs since there is no firmware to check them against: `GET /api/v1/info` carries `ports` — one entry per terminal with `port`, `name`, `access`, `dataType`, and optionally `unit`, `minimum`/`maximum`/`default` and `class` — and `dmx` only on a node that forwards a universe; `/api/v1/config` takes `{ mqtt: { broker }, dmx?: { protocol: "sacn", universe } }` and persists it, and accepts `dmx` only where the description declared one; the mains flag is descriptor bit 6, reachable through the same `/info` as `module.flags` (a `mains=1` TXT key lets the panel warn without the round trip); input events are `{ state, edge, ts }` and readings `{ value, unit, ts }` on the same `input/<n>` topic, with `unit` a UDR name; output payloads follow the port's `dataType` rather than the module — `{ state }` for a boolean, `{ value }` for a number, `{ r, g, b }` for a color, `{ text }` for a string, and no `{ brightness }` anywhere; `POST /api/v1/state` takes `{ outputs: { "<n>": payload } }`; `status` is the literal `online`/`offline`, retained, with `offline` as the will; health is `{ uptime_s, temp_c, poe_class, errors }`; the DMX module lists `sacn` in `caps` and listens on unicast 5568 for its configured universe; and TXT `sn` matches the instance short serial, one module per node. `mod` and `caps` in the TXT record stay an inventory shortlist — filtering and the mains warning — never the basis for control.

### 12. The node graph (done)

Covers the spec's *Node-Based Workflow*: "visually connect triggers, events, playback
actions and automation logic".

`triggers` is gone. A rule was a source, a condition, a delay and an action in a row,
which is a four-node chain — so the graph replaced it rather than sitting beside it,
and `showfile::upgrades` redraws every existing trigger as a flow on the next open.
One evaluator, one meaning, and the thing a row could not say — two contacts into an
`And` — is now drawable.

`flows`, `flow_nodes` and `flow_edges` are three PERSISTED collections rather than two
`Vec`s on one entity, so dragging a node patches one row instead of rewriting the
graph and two operators moving two different nodes both keep their work. Adding all
three needed no edit in `engine/mod.rs`: task 2's registry-driven dispatch held.

The design decision everything else follows from is that a port carries either a
**level** or a **pulse**. A level stays put; a pulse is an instant. Sources emit
levels, `And`/`Or`/`Not` combine them, and a `Condition` is the only thing that turns
one into the other — by noticing a *change*. That asymmetry is what stops a warm room
firing a cue forty times a second, and having it in the type system means the editor
refuses the connection rather than the evaluator refusing the graph.

Node `active` is SYNCED, so a graph lights up as signals pass through it on every
console watching. That is the reason to draw it at all: a diagram that shows its own
state is an instrument.

Two things turned up while building it:

- A button press is a write to `last_fired_at`, not a message. That fell out of
  wanting a press to work from a tablet: the leader is the only node that fires
  anything, and a replicated field change already reaches it by the path everything
  else takes.
- A `Watch` node offered every driven parameter and could never fire for any of
  them, because playback applied fades with LOCAL lifecycle and never queued an
  input event. A cue's own output is show state like any other, so fades now reach
  the flow tick — gated by the set of parameters some `Watch` actually names, since
  this runs at 40 Hz per fixture in a fade.

Left open:

- Nothing decides what a cycle *means*. It terminates rather than hanging, which is
  right for a drawing mistake and not an answer for a graph that wants feedback.
- An action still loses to a running fade writing the same key. Task 11 documented
  it; drawing it does not settle it.

### 13. The stage view (done)

`Fixture::position` went in with the patch in task 5 and could only ever be set to
the origin, so the rig had coordinates nobody could enter and nothing drew. Two
views now read them, and one of them puts them there.

**Assets.** The first bytes in a system that was otherwise all fields. A ground plan
is a few megabytes, and putting it in the oplog would put a copy in every operation,
every snapshot and every catch-up — so `assets` is a blob table beside the show,
addressed by the sha256 of its own contents, with `POST /assets` and
`GET /assets/{sha}` beside the WebSocket that was until now the entire HTTP surface.

Content addressing carries more weight than it looks. The id *is* the check, so a
station that has never seen a plan fetches it from one that has and verifies what
came back; the same drawing uploaded twice is stored once; and the response can be
cached for ever because its contents cannot change. `Station` gained `http_addr` so
there is somewhere to fetch from, and a relayed request is answered locally or not at
all, so a ring of consoles cannot forward one request round between them.

PDFs never reach the backend. Page one is rasterized in the browser, which keeps a
document engine out of both stage views and off the main bundle.

**The plan.** `StagePlan` is the drawing plus the two numbers that make it a map:
where its top-left corner sits in the room, and how many meters one pixel covers. The
second comes from clicking two points and saying how far apart they really are, which
is the whole of calibration. Fixtures are dragged onto it and their live color and
level fill the symbol, so the view is both where the rig is and what it is doing.

**Axes.** This is the first place in the system that had to commit: **Y up, X to the
right seen from front of house, Z downstage towards the audience.** Z is chosen
rather than inherited, and two things agree on it — a ground plan is drawn with the
audience at the bottom of the page, and the 3D camera looks up −Z. A plan therefore
lies on the floor with no flip anywhere.

**The rig in 3D.** Threlte over three.js, opening at the FOH perspective the spec
calls primary. Fixture bodies, a beam cone each, and a spot light so the floor shows
the state as well as the air. Both views read `lib/stage.ts`, so they cannot disagree
about where anything is.

Left open:

- Pan is taken as 540° about the way a fixture hangs where the type says nothing —
  task 45 made that a fallback rather than the answer — because `FixtureType` carried
  no real ranges. Right about which way a head is swinging and wrong in detail for
  any particular one.
- Nothing prunes an asset. A replaced plan's bytes stay in the showfile.
- The plan is one drawing on one plane. Sections, multiple decks and a plan per
  level are all the same schema and none of the UI.
- MVR and GDTF. `StagePlan` and the asset store are the two things an import needs,
  so nothing here is in its way.

### 14. The programmer and cue editing (done)

The console could play a cue but nobody could *make* one. `Cue.captures` was written
as `[]` at creation and never touched again, no control anywhere set a fixture value,
and the spec's §Programming — the programmer buffer, parking, the store menu,
puppeteering pan and tilt in 3D — was the part the roadmap called the biggest single
piece.

**The priority rule.** The decision everything else follows from: **for every
parameter the programmer holds, the programmer wins over playback**, until that value
is cleared or stored. This is the first explicit priority rule in the system, and it
is the standard one — MA and ETC both work this way.

What it does *not* do is stop the cue. Fades keep running underneath, and what they
would be showing is kept current as they do, so a value released or stored lands
where playback has got to rather than snapping back to where the cue was when the
operator grabbed it. That is the difference between an override and a freeze, and it
is what lets a look be built during a fade.

Anything else that writes a live value — a flow action, an input off a device — is
not fought with. It writes; the overlay notices on the next tick, treats what it
wrote as the new value underneath, and covers it again. The open question task 11
recorded ("an action loses to a running fade") is still open and still a product
question; what is settled is that neither of them beats the operator's hands.

**Where it lives.** `programmer_values` is a SYNCED collection — replicated to peers
and frontends, never persisted. A showfile that reopened asserting somebody's
half-finished look over playback would be a fault, not a feature. Entry ids are
*derived* from the fixture and the parameter key rather than minted, so two consoles
grabbing the same fader write the same row and converge instead of leaving two rows
that take turns reaching the output.

**Storing and editing.** A store menu shows what is about to be written — fixture,
parameter, value, one checkbox each, as the spec asks — with merge or replace, a new
cue or an existing one, and a *keep the programmer* option. Editing a cue is load,
tweak, Update: the cue is read into the buffer and taken, changed there, and written
back on Update. Not live editing — a cue that rewrote itself as a fader moved would
have no way back from a mistake, and would be doing it on every console at once.
`Show::editing_cue` is SYNCED so the second console shows the same banner rather than
quietly storing over the first one's work.

**Puppeteering.** The spec asks for pan and tilt by grabbing the axis, "just like it
would behave in real life". In 3D a selected head wears a pan ring, a tilt arc lying
in the plane it is currently panned to, and a disc where its beam lands on the floor;
dragging any of them projects the pointer ray onto the plane that axis turns in and
reads the angle off it. The plan view gets the same beam-spot handle, plus a level
ring, in world units. Both write through the programmer, never into `live_values`.

A ring is *turned*, not aimed: the axis moves by however far the pointer has gone
round since it took hold, from wherever the axis already was. Reading the absolute
angle instead — which is what the first version did — snapped the head to the pointer
the moment the ring was touched, which is not what taking hold of a yoke does. The
turn is added up one move at a time, each wrapped to the short way round, so a drag
that passes behind the fixture keeps counting instead of flipping.

The beam-spot handle is capped at a distance worth drawing. A beam near the
horizontal lands arbitrarily far away and one above it never lands at all, so the
honest answer is a point tens of meters off the plan — and a drag that flattened the
beam sent the handle off the screen mid-gesture, which read as the handle simply
coming away in your hand.
`interactivity()` had never been installed, so click-to-select in 3D had been dead
since the view was built; `OrbitControls` became `CameraControls` so that picking a
fixture can animate the camera to it.

Two things about the 3D view worth writing down because both cost an afternoon:

- The orbit controls and a gizmo hear the same `pointerdown` on the same element, and
  by the time any handler could call the camera off it has already begun to move. The
  press is now taken in the *capture* phase, before the event reaches the canvas at
  all, and raycasts the gizmos itself.
- An `<HTML>` overlay with `pointerEvents="auto"` takes pointer events over its whole
  layout box — which, when the panel is moved by a CSS transform, is not where the
  panel is drawn. An invisible rectangle below the quicksheet was eating every click
  on the beam spot. The wrapper is `none` now and the panel itself is `auto`.

And one about the plan view, worth writing down because the symptom pointed
nowhere near the cause. Clicking a fixture filled most of the room with a
white-and-blue rounded band. Nothing in the DOM was that size — every shape measured
a few pixels — and `elementsFromPoint` found nothing there at all, which is the clue:
it was not an element. It was Chrome's own focus ring on the fixture group, which is
focusable, drawn in the element's own coordinates. On a plan those are meters, so the
ring was several meters thick and shaped like the bounding box of the fixture's beam.
`svg :focus { outline: none }`, and keyboard focus is shown by the ring the symbol
already has.

Two things were changed while chasing it that are worth keeping on their own terms: a
full-turn level ring is drawn as two half-arcs, because an arc that ends where it
began does not say which circle it meant; and every stroke in that view is measured in
screen pixels through `vector-effect: non-scaling-stroke`, which is what a hairline
wanted rather than a dozen widths each computed as some fraction of the view.

**`u64` is not a `bigint` on this wire.** ts-rs maps every 64-bit integer to `bigint`,
which would be right if the wire could carry one; it is JSON, so a `u64` arrives as a
`number`. The declared type was a lie about every value that turns up, and
`error_count === 0n` is `false` for the `0` that does — so a working sACN output
reported itself unhealthy for ever. pult-codegen now rewrites `bigint` to `number` on
the way out, which is one place rather than an attribute to remember on every `u64`
somebody writes.

And one about the engine. A subscriber watching `show` never heard a field write to
it: patterns are matched against the path a write names, and `show/editing_cue` does
not match `show`. Collections already answered this by broadcasting the collection
after a create or a delete; singletons now do the same. Entities deliberately do not —
that path is `fixtures/<id>/live_values` at forty a second during a fade, and sending
the whole rig each time is what `subscribeDeep` exists to avoid.

Left open:

- **Every drag is an oplog row.** Writes are coalesced to one per animation frame per
  parameter and skipped when the value has not changed, which makes a fader drag tens
  of rows rather than hundreds. It is a reduction, not a fix: the oplog is still never
  pruned, and that is where this belongs.
- **Pan and tilt travel are constants** — 540° and 270° about the way a fixture hangs
  — because `FixtureType` carries no real ranges. Right about which way a head is
  moving, wrong in detail for any particular one. Centering the travel on the hung
  direction also lets a head hung straight down fold 135° past vertical and point up
  and backwards, which no real one does; per-type ranges are what settles it.
  *(Task 45: half settled. `stage.ts`'s `travelOf` reads the type's own `physical`
  range where a GDTF import gave it one, and the constants are the fallback for a type
  that never said. The folding-past-vertical part is untouched: what a head can reach
  is a fact about its geometry, not about how far it turns.)*
- Parking survives Clear and Store, as the spec asks. Nothing yet parks a value
  *across* a showfile reload, because nothing SYNCED does.
- The programmer holds a parameter or it does not. There is no partial override, no
  release time, and no touch-sensitive designer fader — that last is its own item in
  the spec and needs hardware to mean anything.

### 15. The workspace (done)

The main page was a fixed sidebar and six tabs, so the 3D rig, the values and the cue
list could never be seen at once — which is exactly what programming needs.

Panels now live in a tree of splits and tab groups: drag a tab to any edge of any tile
to divide it, or to the middle to stack it, and drag the gutters to resize. Six
presets ship built in and are always available; an arrangement worth keeping is saved
into the show as a PERSISTED `layouts` row, so the console next to it opens the same
way.

Two decisions worth recording:

- **Layouts are the show's; which one you are looking at is yours.** Two operators at
  two screens plainly want different tiles up, so the active layout and any unsaved
  rearranging live in `localStorage` rather than in the showfile. Rearranging never
  saves on its own — otherwise a busk on a spare screen would rewrite the layout
  everyone else is using.
- **The schema does not know what a panel is.** `LayoutNode` holds panel ids as plain
  strings, and one file in the frontend turns an id into a component. A layout saved
  by a newer build opens on an older one with the unknown panel simply missing.

The tree keeps two invariants after every operation: no split contains a split running
the same way, and no split has fewer than two children. The first matters because a
gutter drags the two tiles either side of it, and nesting would make some gutters move
tiles that are not next to them.

Panels that were the sidebar — show, session, devices — are ordinary panels now, and
the stage tab's two halves became two panels so both can be open together.

Left open:

- A panel can only be open in one tile at a time. Two views of the same plan at
  different zooms is a reasonable thing to want and is not possible.
- Nothing is responsive. A tree of tiles on a phone is a tree of very small tiles, and
  the spec asks for tablets and phones.

### 16. Something to install (done)

Everything up to here was two processes started by hand. `cargo run -p pult-backend`
served `/ws` and `/assets` and nothing else, the console was Vite on another port
reaching across origins to a hardcoded `ws://localhost:7700`, and there was no
release, no CI, no README and no LICENSE. A console nobody can install is a
program, not an instrument.

**The frontend is in the binary.** `rust-embed` over `frontend/build`, served as
the router's fallback so `/ws` and `/assets` are still matched first. One artifact
is the whole console.

The decision that everything else follows from is what that does to *where the
backend is*. The page now comes from the station, so the socket is on the origin
the page came from, and the question the `?port=` query string existed to answer
stops being a question. `endpoint.ts` is the only place that decides, `?port=`
survives as a way to name a second station on the same host, and `/api/config`
answers what a page genuinely cannot work out for itself — which station this is
and what version it is running. It is deliberately not asked *before* connecting:
a console must not wait on a request to make its first one.

The build is precompressed, so the `.br` beside every file was squeezed once here
rather than on every request from every tablet in the room.

**The console is a desktop app.** `crates/pult-gui` is a window around
`pult_backend::start`, which meant splitting `pult-backend` into a library and a
thin binary — worth doing on its own, since `main.rs` had been the only definition
of what starting a station meant.

The window points at `http://localhost:<port>`, the server it has just started,
rather than at a copy of the frontend bundled beside it. That is the choice worth
recording. It means the app and the tablet in the rig are the same page from the
same origin, there is one frontend to build, and the desktop build cannot drift
from the one everybody else uses — which is the MA web-remote arrangement, and
the reason the app defaults to port 7700 rather than asking the OS for one. It
also means Tauri's IPC is not available to that origin without a capability
naming it, so there is no native file dialog yet.

A second console on one machine is an ordinary thing to want, so a taken port
falls back to any port and says so in the title bar rather than refusing to start.

**The simulator has a window.** `tools/openhaunt-node-sim-gui`, and the thing it fixes
is small and real: `openhaunt-node-sim` can only be driven by typing at its stdin, and
`scripts/demo.sh` does not connect one — which is why the input node has to be
started with `--auto 2500`. Here a contact is a button.

It talks to the node over Tauri's IPC rather than over anything on the wire. The
sim implements the node side of the OpenHaunt protocol and nothing else, and a
debug UI is not part of that protocol. The one thing added to the sim itself is a
`Snapshot` — everything a node knows about itself in one value — because a window
should not have to subscribe to five channels and stitch them together. The panel
writes the port layout out again from the same documents rather than importing it
from `pult-schema`, for the reason the sim exists at all.

**Releases.** `.github/workflows/release.yml`, modeled on the one in
`Dein-Ticket-Shop/printer-client-rust`. Four products for Linux x86_64 and
aarch64, macOS arm64 and Windows x86_64, plus `.deb` for the server and whatever
Tauri bundles per platform. The repository going public is what makes the arm64
half cheap: `ubuntu-24.04-arm` runners are free there, so a Raspberry Pi build is
a native build rather than a cross-compilation exercise.

Two things about it worth knowing:

- **The frontend is built in its own job, once.** The generated TypeScript is not
  in the repository — it comes from the schema — so codegen has to run before npm
  does. Building it once also means every artifact ships byte-identical assets.
- **No `package` × `platform` matrix.** GitHub merges an `include` entry whose keys
  are absent from the base matrix into *every* combination, which is not what
  reading that matrix suggests. One job per platform builds both products.

Two footguns found while building it, both of which cost a window that was simply
blank:

- `devUrl` in a Tauri config wins over `frontendDist` in a **debug** build, so
  `cargo run` loaded a dev server that was not running. Removed; both profiles now
  use the bundled panel.
- `rust-embed`'s `$CARGO_MANIFEST_DIR` interpolation needs a feature flag it does
  not have by default. A plain relative path resolves against the crate root and
  wants nothing.

And four more that only a real tag could find, since every one of them passed
locally:

- The changelog headings were the bracketed Keep a Changelog form. The action
  matches `## 0.0.1` or `## v0.0.1` and nothing else.
- `npm ci` failed on Linux and nowhere else. npm's tree differs by platform, and
  generating the lockfile on macOS left `@napi-rs/wasm-runtime`'s own dependencies
  unresolved — they existed only pinned under `@rolldown/binding-wasm32-wasi`.
  The lockfile is generated in the image CI uses now, and `npm ci` is checked on
  Linux x64, Linux arm64 and macOS.
- `tauri build` takes cargo's arguments after a `--`.
- `beforeBuildCommand` runs from a directory Tauri infers from `frontendDist`
  rather than from the config's own, so `npm --prefix ui` landed one level too
  deep. The panel is built by the workflow instead, which depends on no inference.
- `uploadWorkflowArtifacts` is on tauri-action's main branch and not on the `v0`
  the workflow pins, so bundles that built were discarded. Collected from its
  `artifactPaths` output instead — with the backslashes turned round and the
  carriage returns stripped, because on Windows jq ends its lines with one and
  `cp` then goes looking for a file whose name ends in a carriage return.
- `generate-sbom` finds a version in a virtual workspace manifest, under
  `[workspace.package]`, but no name. It has to be told one.
- Building two packages in one job with the same action twice does not leave two
  archives behind: the second clears the first out of `target/<triple>/release/`.
  Every `pult-backend` archive went missing from a release that otherwise looked
  finished, and `upload-artifact` said so in one line — *"there will be 2 files
  uploaded"* — and carried on. Every upload is `if-no-files-found: error` now,
  because a release that is quietly missing its main product is worse than one
  that fails.

That last one had the same cause as the stray `pult-backend.d` in the archives,
and as the second copy of the binary in there that made every download twice the
size it needed to be: **the archive was cargo's output directory**, wiped and
re-tarred wholesale. `scripts/package-binaries.sh` stages what belongs in a
release by naming it — the binary, the license, the readme — and it is a script
rather than workflow steps so that what goes into an archive can be checked on a
laptop before it is checked on a tag.

The cost of finding them was six tags. The alternative — a Docker container
reproducing the Linux half — found the worst one in a minute, and is worth
reaching for before pushing the next one.

Left open:

- **Nothing is signed or notarized.** macOS and Windows both warn on first run.
  The workflow is laid out so this is adding secrets and a few steps.
- **No auto-update.** `latest.json` and a Tauri updater keypair are the next step.
- **32-bit Raspberry Pi is not built.** The arm64 runner is aarch64, which is
  64-bit Raspberry Pi OS.

### 17. Three fields nothing ever read (done)

`Show.is_running`, `Show.active_sequence` and `Fixture.active_preset` were in the
schema from the first sketch of it and never acquired a reader. Nothing in the
backend ever set `active_preset` to anything but `None`. `active_sequence` was
never written at all — a sequence became active by having an `active_cue_index`,
which is where playback actually looks. And `is_running` had a button in the Show
panel that toggled it and one that nothing consulted: the engine ticks whenever
`Playback::has_work()` says there is work, which is a better answer to "is the
show running" than a flag an operator can get wrong.

Removing them costs nothing, which is the point worth recording. All three are
SYNCED, and a SYNCED field has no SQL column — `db.rs` loads by named columns and
the generated migration is unchanged byte for byte after the edit, which the
codegen run proves rather than asserts. There is no `deny_unknown_fields` anywhere
in `crates/`, so a showfile or a peer that still mentions them deserializes fine
with the field dropped on the floor. An old oplog row naming one is skipped with a
warning on catch-up, in `apply_peer_operation`, which already handles a path that
no longer resolves.

The lifecycle test that proved a SYNCED field is not persisted was written against
`is_running`, so it now runs against `editing_cue` — the SYNCED field on `Show`
that does have a reader, and the one whose loss on reload would actually be felt.

### 18. The shape of an effect (done)

Types only, no engine: `EffectSpec`, `SpeedMaster`, and the fields on `Cue`,
`Sequence`, `Fixture` and `DiscoveredDevice` that carry them. Nothing renders yet,
which is the point — the wire format and the storage format are settled before
anything depends on them.

**One primitive for sine and chase both.** A shape on intensity and a red-green-blue
chase look like separate features and are separate features on most consoles. They
differ only in what a cycle position maps to: a `Curve::Shape` reads a level out of a
function and scales it between `low` and `high`, while `Curve::Steps` looks the
position up in keyframes that carry real `ParameterValue`s. How fast, which way,
where in the cycle this fixture sits — the same question either way, so it is asked
once, in one envelope. That is why `EffectSpec` has no `kind` field.

**Phase is a number, spread is a memory.** `EffectSpec::phase` is this fixture's
absolute offset, worked out when the operator applied it. `Spread` records *how* they
asked, so the GUI can re-apply the same arrangement to a different selection, and the
engine never reads it. Rendering is then a pure function of one entry rather than of
an entry plus its position in a selection that may since have changed — which matters
because two stations must not disagree about what "third of five" means.

**Where an effect is measured from.** `EffectSpec::t0` is `Some` in the programmer,
set when it was applied, and `None` in a stored capture, where the cue's new
`Sequence::went_at` is the anchor. So `go_next` and `go_to_cue` now take an optional
`at`, and the frontend passes `Date.now()`. Commands run per station from the same
arguments, and that is the whole mechanism: a Go carrying its time makes every
console anchor the cue at one millisecond rather than at whenever its own actor got
to the message. A `Rate::Master` ignores both and uses the master's own `t0`, which is
what keeps every effect on one master in step.

**Tempo is a replicated fact.** `SpeedMaster` is mixed lifecycle like `Cue`: name,
bpm and multiplier persist, `running` and `t0` do not. Every tap and every bpm edit
rewrites `t0` along with the tempo, so a tempo change is a bounded step in phase
rather than a drift that grows — the new rate and the anchor it is measured from
arrive together. A `t0` of 0 after a reload is a defined anchor, not a missing one.

**The first LOCAL entity field.** `Fixture.live_effects` and `live_fades` are LOCAL,
which the macro has supported since task 2 and nothing had used. Every station works
them out for itself from replicated state, so broadcasting them would be sending each
console a slower copy of what it already has. They exist for the two readers that
cannot compute them: an output plugin deciding whether to hand a shape to a node
instead of streaming samples at it, and a panel drawing where each fixture sits in
its cycle. The generated migration confirms it — `speed_masters` appears with its
four PERSISTED columns and `fixtures` gains none.

**The trap worth naming.** `fixture_type_id` is a UUIDv5 over the serialized
`NodeDescription`, so a port's effect capability must not be a field on
`PortDescription`: firmware that started advertising effects would give every adopted
node a fresh fixture type and orphan every parameter already patched against the old
id. `effect_capability_from` reads it out of the raw `/info` body instead, the way
the mains flag already is, and a test pins the id across a description that gains an
`effects` block.

No migration anywhere. `captures` is one JSON column, `#[serde(default)]` covers the
new keys, and a cue or sequence written before any of this reads back with no effect
and no anchor.

### 19. The effect pass (done)

`model/effects.rs` renders; `playback.rs` decides what is running and what wins.
Nothing has left the console yet — an effect is still turned into a stream of values
like everything else — but the console now has something periodic in it.

**Two clocks, because there are two questions.** `Playback::tick` takes both an
`Instant` and a wall-clock millisecond now. A fade's progress is an elapsed duration,
and `Instant` is the only clock that cannot go backwards underneath one. An effect's
phase is a position on a clock that every station shares, and `Instant` is not shared
with anything — it is not even comparable between two processes on the same machine.

**The anchor is the cue, not this station's arrival.** `start_cue` places the
sequence's `went_at` on the monotonic clock and starts the cue's fades from there, so
a console that processed the Go 600 ms late starts its fade 600 ms in rather than at
the beginning. Before this, two stations were visibly out of step for the length of
every fade. For an effect it would have been worse: out of step for good, because an
effect never arrives anywhere to resynchronize at.

**Precedence, which falls out of the write order.** The overlay writes last, so the
rule is: a programmer effect beats a cue effect beats a cue value, and a plain
programmer value covers all of them. That last one is how an operator takes one light
out of a chase by grabbing its fader, and it is why `Overlay::held` became an enum
rather than gaining a second map. A cue effect under a held key keeps rendering into
`beneath`, exactly as a fade already did, so releasing lands on where the chase has
got to rather than where it was when the fader was grabbed.

**What the plugins are told, and what they are not.** `SetLiveEffects` and
`SetLiveFades` describe *why* a value is moving, and only for the winner on each key.
A plain programmer value over a chase produces no entry at all, and the absence is the
message: it is what tells a node to stop tracing a shape and take values again. Unlike
`emit`, this one keeps a cache of what it last said, because these two fields are
LOCAL and playback is their only writer — there is no other hand for the cache to be
wrong about, which is exactly the thing that made a cache wrong for `live_values`.

**Determinism, concretely.** The inputs to a rendered value are the spec, the speed
master, `went_at` and the wall clock, and all but the clock are replicated. Nothing
accumulates per station, so there is no drift to accumulate. A tempo edit rewrites bpm
and anchor together and is re-resolved on the next tick, which makes it a bounded step
in phase rather than a slide. The rate is resolved every tick rather than stored
resolved, so editing a master reaches every effect following it without anything
having to go looking for them.

One thing worth writing down because it was got wrong first: an effect the programmer
holds with no anchor of its own falls back to the epoch, not to now. Anchoring on the
current tick moves the anchor forward exactly as fast as time passes, and the effect
sits perfectly still.

Left open:

- **No amplitude fade into an effect.** An effect starts at full size the moment its
  cue goes. Fading a chase up is a real thing to want and it needs a second envelope.
- **Inter-station clock skew is assumed, not measured.** Every station is taken to be
  NTP-close. A 50 ms skew on a 2 Hz chase is a tenth of a cycle, which is visible. The
  peer heartbeat already measures round-trip time in `infra/sync/peer.rs`, so an offset
  could ride along on it; nothing does yet.
- **A tick never idles while an effect runs**, on every station, and a 500-fixture rig
  is 500 writes a tick. `emit` drops the no-ops, but the work is still done. This is
  the same question task 10 left open about partitioning, arriving from another
  direction.

### 20. Telling a node the shape instead of the samples (done)

The console side of the wire. A node that can trace a shape for itself is handed a
description and then left alone; one that cannot sees exactly what it always saw.

The arithmetic is the argument. A three second fade at 40 Hz is a hundred and twenty
MQTT messages to a node that could have been told "go to 1.0 over three seconds"
once. A chase is worse: it never stops. `drive_the_ports` now sends each port the
least it needs to hear — a shape, or a timed `set`, or the stream of values — and the
tests mostly assert what was *not* sent.

**Capability is per port and per shape.** A relay that can chop a square wave has no
way to trace a sine, and a port that lists its shapes lets the console find that out
without trying. Absent means the old behavior, so nothing is negotiated and firmware
that has never heard of any of this is unaffected. It is read out of the raw `/info`
body rather than through `PortDescription`, for the reason task 18 records, and a
test now pins that end to end by adopting the same node twice — once advertising,
once not — and asserting one fixture type.

**Two messages, in order, to stop.** Taking a light out of a chase is `{"clear":true}`
and then a value, and the plugin drops its record of what the port was last sent so
the value goes out even when it looks unchanged. The node has gone back to holding
whatever the shape left it on, which is not what the console last recorded sending it.
Either message alone leaves the light wrong.

**A clock, because a phase needs one.** `openhaunt/clock`, retained, once a second
while this station is driving. Retained matters: a node connecting between ticks gets
an answer on subscribe rather than rendering against a guess for up to a second.
`seq` counts up so a node can tell a fresh sample from a retained one replayed after
the broker restarted. This is the first periodic thing in `DeviceManager::run`, which
until now was entirely event-driven.

Only the driving station publishes it. A follower putting its own idea of the time on
the leader's broker would give every node two answers, and the entire point of the
topic is that there is one.

**A timed `set` degrades to an untimed one.** The destination sits at the top level in
the port's ordinary payload shape and the timing rides beside it, so a node that
ignores `fade_ms` still lands on the right value — just immediately. That is the
fallback the whole design leans on: unknown keys are harmless, so no version has to be
agreed.

Nothing on the console renders differently. Art-Net, sACN and the universe cache still
read `live_values` and are untouched.

### 21. The simulated node renders for itself (done)

The other end of task 20. `openhaunt-node-sim` now advertises what each of its ports
can trace, accepts a descriptor, and animates on its own while nothing on the network
says anything to it.

**Written from the documents, not shared with the console.** `src/motion.rs` is a
second implementation of the five shapes, the five easings and the cycle arithmetic,
and it deliberately imports nothing from `pult-schema`. That is the reason the
simulator exists: two implementations that agree because they were both written from
the protocol prove the protocol is unambiguous, and two that agree because they share
a module prove nothing. Both test suites assert the same numeric table, and
`test_curve.c` in the firmware will be the third.

The one shared constant is the clock topic, and the end-to-end test asserts the two
crates' spellings of it match — a shape is only as good as the clock under it, and a
clock published where nobody is listening is no clock at all.

**Every write to a port goes through one place.** `Node::write_port` is the single
answer to "where is this port", used by a `set` off MQTT, by `POST /state`, and by
`run_renderer` forty times a second. So `GET /api/v1/state` and the panel both see a
port that is genuinely moving rather than a description of one that might be, and the
end-to-end test can prove the node moved by reading it twice.

**A `set` always cancels.** A console that has decided to send a value has taken the
port back; a shape still running underneath would overwrite it on the very next tick.
Clearing an effect leaves the port exactly where the shape had got to, which is why
the console follows a clear with a value — this node has no opinion about where a
stopped chase should leave things, and inventing one would be inventing state the
console does not know about.

**The clock estimate is smoothed and slew-safe.** The first live sample is taken
outright; later ones move a fifth of the way, because the error being corrected is
one-way network latency and a jump straight to each sample would jog a running effect
by however much that varied. A retained sample only ever seeds: the broker replays it
on subscribe and it was published at an unknown time in the past. A `seq` that goes
backwards means the broker restarted, and the estimate starts again rather than being
dragged through a number from before the gap.

**The editor can lie, and the config checker says so.** A `readonly` port that
advertises effects is a promise nothing will ever ask this node to keep, and a string
port that lists shapes is claiming there is something between two strings for a sine
to trace. Both are `problems()`, not deserialization failures, so a config file with
one still loads into the editor to be fixed. `configs/fog-machine.json` and
`configs/mirror.json` both advertise now, and the mirror's engraved line advertises
steps and no shapes, which is the honest answer for a string.

### 22. The firmware renders too (done)

Two commits in [the firmware repo](https://github.com/OpenHaunt/node), not this one:
a pure-C core with host tests, then the integration. `oh_curve.c` is the third
implementation of the numeric table, after `model/effects.rs` and the simulator's
`motion.rs`, and the three share no code by design.

**What the bench showed.** A 0.5 Hz sine, applied from a running the-pult to an
adopted ESP32-1732S019, is *one* MQTT message and then twelve seconds of silence
while the strip port moves on its own. At 40 Hz that window used to be 480 messages.
A three second ease-in-out fade arrives as one timed `set` and the node walks it:
0.003, 0.10, 0.33, 0.66, 0.90, 1.0.

**The clock is not a formality.** Between an NTP-synced node and an NTP-synced
console on one LAN, the measured offset settled around -100 ms. That is well over a
tenth of a cycle on a 2 Hz chase, and it is exactly the skew `openhaunt/clock` exists
to absorb — the assumption that two NTP clients agree closely enough to share a phase
turns out to be worth checking, and does not hold.

**A plain `set` always cancels.** Stopping an effect is a clear and a value, and
`MqttLink::publish` spawns a task per publish, so the two can arrive either way
round. On the bench they did: the value landed before the clear. Both orders leave
the port in the right place, because a value takes the port back on its own — which
was designed in rather than discovered, but it is good to have watched it happen.

**A node upgraded in the field advertises nothing until its module is re-applied.**
The description is stored, and one written before the `effects` bits existed has none.
`oh vmod preset led` fixes it; a real module's EEPROM would carry the new field.
Worth knowing before wondering why the console is still streaming values at a node
whose firmware plainly supports better.

Three smaller things the compiler and the bench found, in the order they hurt:
a `-Wformat-truncation` error the host clang build does not produce but the Xtensa
GCC one does; a 1 KiB default MQTT RX buffer that would have dropped a sixteen-step
chase silently, now 4 KiB; and a `display_dirty` flag added and then removed on the
spot, because the display already marks itself dirty on any `OH_EVENT` and the field
had no reader — which is the same fault task 17 spent a commit removing.

### 23. View by default, edit on purpose (done)

The rule, the shared controls it needs, and the Patch panel as the worked example.

**Why a lock at all.** A console is a tablet gaffer-taped to a truss as often as it
is a desk with a mouse, and every panel written so far is two things at once: a view
of the show and a way to change it. On a laptop that costs nothing. On a tablet, a
delete button eight pixels from a row selector is a fixture unpatched during a show.
So a panel that can change the show opens read-only and says so, and the operator
unlocks it deliberately.

**The toggle is in the tile chrome, not in the panel.** It is the same control with
the same meaning everywhere it appears, and a panel's own buttons are exactly what it
must not be mistaken for. `PanelMeta.editable` marks which panels get one; closing a
panel locks it again, so reopening it an hour into a show does not put an unlocked
delete under a thumb with nothing having said so.

**Controls are removed from the DOM, not disabled.** A grayed-out button invites a
second, harder press. One that is not there says what it means. In view mode the
Patch panel is text cells and the row selectors — because selecting a fixture changes
nothing about the show and is what an operator does most.

**`styles/controls.css`, beside `tokens.css` and with the same policy.** Tokens say
what the colors are; this says what buttons, inputs and rows look like. Panels
written before it keep their own styles rather than being churned. `--hit: 44px` is
the target every converted control is built to, but a control reaches it with padding
rather than by *being* 44 pixels — a row of 44px faders puts four on a tablet screen.
The exception is the fader itself, which is dragged rather than pressed and so has to
be the size of the gesture: that is what `--fader-h` is for.

**Two kinds the picker was missing.** `Raw` and `Named` were left off the parameter
list on the reasoning that neither is chosen by name — a raw channel is addressed by
its binding, and a named parameter comes from a device describing itself. Both
arguments are right about where those kinds *come from* and wrong about who has to
type one: a light nobody has written a profile for is mostly raw channels, and
building its type by hand was impossible without editing JSON. So `kindFromLabel`
takes a name, and `kindOption` joins `kindLabel` — the two answer different questions
and a `<select>` needs the other one. A named parameter shows its own name, because
the word "Named" tells an operator nothing about which port they are looking at.

**Two things the browser found.** Per-parameter `default_value` had a schema field, a
reader in the output plugins and no way to set it; it is a `ValueControl` in the type
editor now, so a moving head can rest centered rather than hard left. And seeding a
fresh show broke: `fixtures/__create` refused a body that omitted `live_effects`,
which no client can know. LOCAL fields are `#[serde(default)]` now — a field the
station works out for itself is not one a client should have to name.

### 24. Speed masters (done)

A tempo several effects follow, and a big button to tap it with.

**Tap writes the tempo and the anchor together.** That pairing is the whole reason a
tempo change is a bounded step in phase rather than a slide: every station re-resolves
from the new bpm measured from the instant of the tap, so they all land in the same
place rather than each drifting on from wherever it happened to be. Editing the bpm by
hand re-anchors for the same reason, and starting a stopped master starts its beat
*here* rather than resuming a cycle that has notionally been running the whole time it
was off.

**The average is over the run, not the last gap.** A hand is not a metronome, and at
120 bpm a single 40 ms slip is 10 bpm — plainly audible. Anything before a two-second
pause is dropped, because that is the operator stopping rather than tapping very
slowly, and counting the pause as an interval would drag the tempo down for the next
several taps. The panel shows how many taps are in the run, which is the difference
between a tempo you trust and a number that appeared.

**Tap and Run/Stop stay live when the panel is locked.** Both are done during a show,
at speed, and a lock that stopped an operator following a tempo change is a lock
nobody would leave on. What the lock covers is renaming, the multiplier, and delete.

One beat clock for the panel rather than one per master: a dozen masters would be a
dozen animation frames doing the same arithmetic against the same millisecond.

`beatPhase` wraps rather than truncating, so a master whose anchor is slightly in the
future — which clock skew between two consoles makes ordinary — puts its dot at the
top of the beat rather than at a negative position.

Found by driving it: the create form used `autofocus`, which browsers apply on page
load and not reliably to an input that has just been inserted. Every other panel here
uses the `focusOnMount` action, and now so does this one.

### 25. The effects panel (done)

Where a chase is built. No Edit toggle — this panel *is* an editor, and it writes to
the programmer, which is the scratch buffer.

**The waveform is the panel.** An operator asking for "a chase across these six"
wants to see six dots moving round one curve, not read six phase numbers. The dots
are drawn from the same arithmetic `model/effects.rs` renders with, so they are where
the lights are; a browser that worked it out differently would be drawing a lie, and
`effects.test.ts` asserts the same numeric table the engine's tests do.

**Spreads are where "make them chase" becomes a number per fixture.** Even, Chase,
Reversed, Center out, Wings, Groups and Random, each tested at one, four and five
fixtures — a selection of one has to survive every one of them, because "chase these"
with one light selected is an ordinary thing to do by accident and dividing by n − 1
would give NaN. Chase is `i / n` rather than `i / (n − 1)` on purpose: the last
fixture should be one step short of the first, not on top of it, or a four-light
chase looks like three.

**A random spread is a seed, not a roll.** `Math.random()` would make the phases a
fact about this browser at this moment, which is exactly what they must not be. The
seed is stored and the phases are rebuilt from it, so two consoles chase identically
and a reload does not reshuffle the rig. Reseeding is how you ask for a different
arrangement.

**One `effect_id` across the selection**, so the panel can gather a selection's worth
of specs back into one editable effect rather than the operator finding six unrelated
sines to change one at a time. The anchor is set on Apply, not on opening the panel:
one set when the panel opened would start the effect part way through its first cycle.

`setEffect` writes straight through rather than staging like `setValue`. Applying an
effect is one deliberate act, not a fader being dragged, so there is no burst to
coalesce — but it does clear any pending value for the same key first, or a drag
still in flight would land after it and cover it.

**A chip in the values panel, not a number.** The value under an effect is only where
it falls back to, so showing it would show a number the light is not at. The chip says
what has the parameter — `sine · 0.5 Hz` — and opens the effects panel, for which
`revealPanel` is new: bring a panel to the front wherever it lives, or open it if it
is not on screen. Where in the workspace a panel sits is not something an operator
should have to know to follow a link.

Two things the browser found. The parameter picker bound a null while the effect used
a fallback, so it drew a blank box over a working effect. And `bpm` is an `f32`, so a
tapped 56.1 comes back as 56.099998474121094 and a number input shows every digit —
rounded for display now, which is a console that can count.

### 26. Cue timing, and what a cue is actually doing (done)

The backend has had per-capture fade, delay and follow-after since task 3, and the
frontend has never had anywhere to type them. It does now, along with the two things
fractional cue numbers were always for.

**A cue list says what was asked for; the running strip says what is happening.**
During a three second fade or a running chase those are different things, and the
difference is exactly what an operator wants to see. It reads `live_fades` and
`live_effects` — the LOCAL fields task 19 added — and shows only what *this cue* put
there: a programmer effect over the top is the operator's, not the cue's, and saying
otherwise would be a lie. Fades are blue and arrowed because they are on their way
somewhere and will stop; effects are amber because they will not.

**Insert, at last.** `Cue.number` has been a float since the first sketch and nothing
ever inserted, so cues were numbered by counting. `insertNumber` takes the midpoint,
which is how a list survives being inserted into repeatedly without renumbering
everything below — and appending to a list that ends at 4.75 gives 5, not 5.75.

**Dragging a cue changes the order and not the numbers.** `cue_ids` is `ordered` in
the schema, so that is what a drag rewrites. Renumbering would make a cue an operator
calls "cue 5" stop being cue 5 because somebody moved cue 2, which is the one thing
cue numbers exist to prevent.

**GO and reset stay live when the panel is locked.** Running a show is what the panel
is for. What the lock covers is rewriting the cue list while it is being run from:
rename, delete, insert, reorder, and the timing — a fade time changed by a mis-hit is
a look arriving at the wrong moment with nothing on stage to say why.

The store menu gains a fade, a delay and a curve per capture, cue-level fade in and
out, and a follow mode. Zero on a capture means "use the cue's", which is what
`start_cue` already did, so leaving every row alone gives exactly the behavior the
console had before there was anywhere to type these.

`DEFAULT_FADE_MS` replaces the hardcoded `500` and the `0, 0, 0` that every stored
capture used to get.

### 27. Devices, plans, positions and a flow's name (done)

The remaining gaps where the backend had a field and the frontend had no way in.

**A device's detail.** Address, host, firmware and protocol version, module id and
serial — and a port table with a *Can trace* column reading the capability the node
advertised in `/info`. Behind a disclosure because it is what you look at when
something is wrong and clutter the rest of the time. Adopt and Forget go behind the
lock; Find and Select stay live, because neither changes the show.

**More than one plan.** A show has as many as it has rooms, and the panel showed the
first and offered no way to reach the others — worse, the upload button *replaced*
the plan you had, so a second room cost you the first. There is a picker now, `New
plan` adds, and `stores/stage.ts` holds which one this browser is looking at so the
3D rig draws the same room's floor. Not show data, for the same reason the layout is
not: two operators at two screens want different rooms up.

**Plan rotation.** `stage.ts` has rotated plans since positions landed and nothing
could set the angle. A drawing squared up to the page is rarely squared up to the
room.

**Positions by typing.** Dragging in the plan is right for a whole rig at once and
useless for the one light that has to be at exactly 4.2 meters because the drawing
says so. `PositionEditor` gives x, trim and z — trim, because that is the word on the
plot an operator is copying — and a checkbox that turns a `Point` into an `Axial` one
with a direction vector. `splitPosition`/`joinPosition` keep the two forms from
drifting apart: they are the same fact with one detail added, and an editor should
not make somebody choose a variant before they can type a number. A new direction
points straight down, because a light with no aim yet is hanging, and aiming it at
the origin would point an upstage light across the room.

**A flow's name.** How you find one in a list of twenty, and there was no way to
change it. Double-click, behind the lock beside delete.

Found by driving it: the maximized view draws its own chrome and had no Edit toggle,
so filling the screen with a panel — exactly when there is room to edit it — was the
one place the lock could not be undone. And the device row was a flex row, which laid
the new detail panel out *beside* the name instead of beneath it; it is a grid now.

That leaves, from the gap list: device rename and configuration, blind, highlight and
fan, go-back, release and rate, and a timecode source. All of them want backend work
first except blind, which wants a second programmer buffer.

### 28. The demo, and what is left (done)

`scripts/demo.sh` starts a third node on `configs/fog-machine.json`, whose fog output
advertises every shape — so the demo has something to point at when it claims an
effect leaves the console as one message. Its "Try, in order" gains the effect, the
tap, the fade and the read-only patch, and now ends at thirteen steps rather than
eight.

`scripts/demo-seed.mjs` seeds a 120 bpm master at half speed and a third cue,
*Possession*, with a color sine on the two heads half a cycle apart. Verified by
running it: both resolve to 1.0 Hz off the master, and the two heads' blue channels
sum to 1.00 at every reading, which is what "half a cycle apart" means when you can
see it.

Two stale things removed. The state table said effects and timecode were "not
started" with no schema; they are now separate rows because one is done and the
other is not, and `FollowMode::Timecode` has existed unimplemented since task 3.
And task 16 still listed "the simulator's panel cannot restart the node" as open,
which `Stopper` fixed.

**What is left of the GUI gaps**, all of which want something before they can be
built rather than being merely unwritten:

- **Device rename and configuration.** A node's name comes from its TXT record and
  `POST /api/v1/config` takes one. Nothing asks. *(Names done: the node's own in
  `cf5badd`, its ports' and heads' in task 101.)*
- **Blind.** Programming a look nobody sees needs a second programmer buffer, and
  the priority rule in `playback/programmer.rs` currently has exactly one overlay.
- **Highlight and fan.** Highlight wants a temporary override above the programmer;
  fan wants the spread arithmetic from task 25 applied to values rather than phases,
  which is a smaller job than it was before that landed.
- **Go back, release, and rate.** Going back needs the cue *before* this one on the
  same anchor arithmetic; rate is a live multiplier on a running fade, which the
  `Fade` struct has no room for yet.
- **A timecode source.** `FollowMode::Timecode` was matched and ignored, and task 66
  removed it in favor of the `timelines` collection. It should
  wait for the beat-grid work rather than sit beside it.

Task 8 — the WASM plugin runtime — is still the largest thing not started, and is
next.

### 29. What a tick actually costs (done)

Task 19 left this open as a worry rather than a number: an effect never arrives
anywhere, so a station running one never idles. Before effects existed a settled show
stopped ticking; now a show with a chase up ticks at 40 Hz for as long as it is up, on
every station. Measuring it found a real bug.

**`ShowView` scanned the fixture slice for every lookup**, which made the tick
quadratic in the size of the rig. `emit` looked up each fixture that moved, and
`live_value` looked one up for every key a fade or an effect started on — both by
walking the slice. Nothing noticed while a settled show stopped ticking, because the
scans only happen on ticks that do work, and before effects there were very few of
those in a row. The struct already indexed cues by id and did not index fixtures; it
does now. A thousand fixtures went from 29% of the tick budget to 16%.

**The numbers, release build, one effect across the whole rig:**

| Rig | `Playback::tick` | Process CPU |
|---|---|---|
| idle | — | 0.2% |
| 500 fixtures | 2.0 ms (8% of the 25 ms budget) | 24% of one core |
| 2000 fixtures | 7.9 ms (32%) | ~137%, over one core |

`Playback::tick` is the small half. The rest is the engine doing one `apply_local`,
one broadcast and one output push per fixture that moved — which is the cost task 19
actually named, and it is linear.

**The failure mode is graceful, and by construction.** At 2000 fixtures the process
is over one core and the tick cannot keep 40 Hz — but the effect still reaches the
top and bottom of its range on time, because a value is computed from the wall clock
rather than accumulated from the last one. A slow tick loses smoothness, not
correctness, and two stations under different load still agree. That is the same
property that makes stations agree at all, arriving somewhere it was not designed for.

Left open, and unchanged: nothing partitions fixture computation, so every station
computes every fixture. Task 10 named that and it is still the answer for a rig where
24% of a core is not acceptable. The obvious cheaper win first is that `emit` clones a
fixture's whole `live_values` map per tick and the engine then serializes it whole; a
per-key write would cut both. Neither is worth doing on these numbers.

### 30. Selection as a question about the rig (done)

The spec has asked for this since the first read and said why: a selection should be
*generated* from the rig by geometric functions and re-evaluated as the rig changes,
"useful for festivals, changing fixtures". Task 14 built the list of ids that comes
first. This is the query underneath it.

**A list of ids is a photograph of a rig that has since been rebuilt.** "The four
movers on the downstage truss" is still true after somebody patches a fifth; a list
of four ids is not. Verified the way it matters: with "every Spot" selected, patching
a third Spot took the count from two to three with nobody touching the panel.

**Read left to right, because that is how an operator says it.** A query is a list of
clauses that each add, narrow or remove — "all the movers, of those the downstage
ones, but not the broken one". A boolean tree would be more general and nobody wants
to type one. Nothing here forecloses a tree if a query ever needs one.

**Hand-picking is a query too.** A click builds an `Ids` clause, so clicking and a
geometric selection are the same kind of thing and combine: shift-click one more
light onto "every Spot" and the geometry still picks up the next Spot patched. There
is one representation rather than a list *and* a query with rules about which wins.

**Order is part of the selection, not decoration.** An effect spreads along it, so
this is what makes a chase run left to right rather than in patch order. Ties break
by name, so two fixtures at the same point come out the same on two consoles rather
than in whatever order each happened to list the rig.

**An unplaced fixture fails every geometric term**, and sorts last rather than to the
origin — where it would sit in the middle of the rig pretending to be somewhere. That
is why `Everything` and `OfType` exist: they are how a rig in flight cases is
reachable at all.

**`pruneSelection` is gone.** It existed because a list could hold a fixture that had
left the rig; a query cannot. The panel that called it no longer needs to know the rig
changed. That is the shape of the whole change: a question does not go stale.

Left open: a query cannot be saved. Groups are the obvious next thing and the moment
they exist the types belong in `pult-schema` rather than the frontend, with an
evaluator beside this one. Until something needs that, one implementation is better
than two that can disagree — the comment at the top of `selection.ts` says so, so the
next person knows it was a decision.

### 31. Taking it back (done)

Every console has an Oops key and every operator reaches for it before they can name
what they meant to do. This is that, plus the shared list of what everyone has been
doing, which turns out to be the more useful half on a two-operator tech.

**There is no undo stack.** The oplog already holds every write in order, and a
second list beside it would be a second thing to keep in step. So an operation
carries three more fields — who asked for it, what was there before, and which
operation it reverses — and undo is a query over the log. Three consequences fall
out rather than being built: an undo replicates to peers like any other write, so a
second station is not left showing a value that has been taken back; the same
person's other client sees it; and redo is undoing an undo, so one mechanism covers
both.

**Undo is per person, not per browser.** That was the ask, and it is the reason the
log rather than a stack: an operator with a desk and a tablet is one person, and
either device takes back what the other did. A browser-local stack could not do that
however carefully it was written. So the show gained a `users` table, a client says
who it is when it connects and again on every reconnect, and every write it makes is
attributed. A socket that came back anonymous would keep working and quietly stop
being undoable, which is the kind of fault nobody notices until they press Ctrl-Z.

**What undoes: everything editable, and nothing that moves lights.** The programmer
counts, patch counts, cue timing counts. A `goNext` does not. Commands are excluded
in `Operation::is_undoable` rather than at the call site, so a new command is
non-undoable by default — the safe direction. An operator who pressed Ctrl-Z
expecting to take back an edit would not thank a console that jumped the sequence
instead; going back a cue is a different gesture and has a different name.

**Undo and redo are told apart by chain depth, not by a flag.** An operation's depth
is how far along a chain of reversals it sits: a change is 0, an undo of it 1, a redo
of that 2. Undo takes the newest thing in effect at even depth, redo at odd. The
first attempt used "does it point at something" and quietly took the change away
again when you redid twice — an undo wearing the wrong label. And a fresh change ends
the redo branch, checked separately, because putting an old value back on top of work
done since is not what anybody means by redo.

**Whether something is still in effect is recursive.** An operation is reversed when
something points at it that is *itself* still in effect, so an undo that has since
been redone no longer hides what it undid. Flat set membership says a change stays
undone after it has been put back, and the second undo of a run then finds nothing to
do.

**The window counts edits, not rows.** Undo reads the most recent 500 authored
operations. Counting every row instead would have made it a window of about a quarter
of an hour, because a station writes its own telemetry into the log twice a second —
so a rename made twenty minutes ago would have stopped being undoable while its
author was still thinking about it. The same filter is what makes the History panel
readable: it lists what people did, and the console's own doing does not appear,
because nobody did it.

**Seeing is shared even though undoing is not.** The History panel shows everyone,
color-coded and named, and marks which entries are yours to take back. On a
two-operator tech the useful question is usually "what just happened", and the answer
is often somebody else. Undos appear as themselves rather than being tidied away,
which makes the list a true account.

Left open at the time: a group undo, which is task 32. Nothing prunes the log yet,
so a long show's history grows without bound. And a user is a name and a color, with
no notion of a station being signed into: two people at one desk have to remember to
switch.

### 32. One drag, one press (done)

Task 31 shipped with a hole in it: dragging a fader wrote a few hundred operations
and Ctrl-Z took back the last one. Right for a rename, useless for a move. This
closes it.

**Only the client knows where an act begins.** The backend sees a stream of writes,
and no amount of guessing at the gaps between them tells a drag from two quick edits
— a slow drag has longer pauses in it than a fast pair of clicks. So the frontend
says: everything written between a pointer going down and coming up carries one
gesture id, stamped on the message in one place, `PultWsClient.set`. A drag reaches
the socket through the programmer's staging, a path proxy and a panel's own handler,
and any of the three remembering to pass a gesture along would eventually be the one
that forgot.

**A gesture is not closed when the pointer lifts.** The programmer stages a move and
writes it on the next frame, and a fan across twenty fixtures is twenty round trips
after that, so a gesture that ended with the pointer would leave its own tail outside
it — and one drag would want three presses to take back. It closes 400 ms later
instead. Closing late is free: the only thing a stale id could spoil is the *next*
gesture, and beginning one replaces the id outright. The same timer gives a held
arrow key a gesture, which is a drag with no pointer to say when it stopped.

**An ordinary write is a gesture of one, keyed by its own id.** That is what keeps
`undo.rs` a single code path rather than two, and it is why a row written before
gestures existed still behaves exactly as it did. `undoes` came to name a gesture
rather than an operation for the same reason, and needed no migration to do it.

**Reversing a gesture writes one operation per thing it touched, not per operation.**
Otherwise taking back four hundred writes would put four hundred rows in the log, and
the log would grow faster the more of it you took back. The value it goes back to is
the one from before the *first* write at that path, which is what "before the drag"
means.

Three rules found by getting them wrong first. **A create is keyed by what it made,
not by where it was written** — two fixtures patched in one gesture are two writes to
the same `fixtures/__create` path, and collapsing them by path deleted one and left
the other standing. **A field written into something the gesture created is dropped**,
because the entity is going away and putting a value back into it first describes a
state nobody will ever see. And **the paths are unpicked newest first**, or a delete
runs before the rename above it and the rename writes into a hole.

**A gesture had to become the unit of `in_effect` and `depth` too.** Reversing a drag
writes one row against four hundred, so three hundred and ninety-nine of the drag's
operations have nothing pointing at them — and undo, looking at operations, found one
of those still standing and took the same drag back again.

Two things fixed on the way past. A peer received `user_id` and `previous` but not
`undoes`, so an undo replicated to another station landed in its log as a fresh
change and the next Ctrl-Z there took back the wrong thing; all four fields travel
now, as one `Authorship`. And the codegen owns `001_initial.sql`, so the oplog's
columns are declared in `tools/pult-codegen/src/main.rs` — a hand-edit to the
migration is overwritten by the next `generate`.

**And a gesture is what finally let the log stop growing at forty rows a second.** A
write inside one replaces that gesture's earlier write to the same path rather than
landing beside it: the row keeps the value the drag started from and takes the one it
ended on, which is exactly the pair undo wants and exactly what a peer catching up on
that path needs. Two seconds of dragging across a selection of twenty went from 2,400
rows to 20. The row takes the new sequence number as well as the new value, and that
is the part that makes it safe rather than merely smaller — catch-up asks for
everything past a sequence number, so a row that kept its first one would be
invisible to a peer that had already caught up mid-drag and would leave it sitting at
whatever value the drag was passing through when the two of them last spoke. Only
within one gesture, because two separate edits to the same path are two things
somebody did and folding them would leave the second with nothing to go back to. And
never a create, for the same reason creates are keyed by what they made.

Left open: a gesture is per client, so two operators dragging the same fader from two
consoles interleave into two gestures that each own half the writes. Undo still does
the right thing for each of them, but "before the drag" means before *their* first
write, not before the pair started. Nothing prunes the log. And nothing outside the
pointer controls opens a gesture — a panel that writes several fields from one button
could, and none does yet.

### 33. Two kinds of setting (done)

The console had no settings. A show had a name; everything else about how a station
behaved was a flag decided before it started and unchangeable from the desk. The
first thing that actually needed one was how far back Ctrl-Z reaches, and it turned
out to need both kinds at once.

**A show setting travels with the show.** `Show.history_depth` is PERSISTED and
replicates, because two consoles working one show have to agree about how far back
undo goes — a station-local number would not be a preference, it would be a
disagreement, and the two desks would give different answers about the same press.

**A console setting belongs to the machine somebody is sitting at.** A
`preferences.toml` in the platform's config directory, read and written over
`GET`/`PUT /api/preferences`. It decides what a *new* show starts with and then stops
mattering, which is exactly what keeps the first rule true. Machine-wide rather than
beside the showfile, which is the opposite of task 17's identity file and for the
opposite reason: an identity must not travel with a copied showfile, and a preference
about new shows has no showfile to sit beside. It is stateless in the router, so a
second console on the same machine sees a change without either being restarted and
there is no copy in memory to go stale.

**The number is changes, not presses.** An undo is a change too and shares the window
with the ones it reverses, so a run of them meets itself around half way: five hundred
changes is on the order of two hundred and fifty consecutive presses. Found by writing
a test that expected ten presses from a window of ten and got five. The panel says so,
because a number whose meaning has to be derived is a number people will get wrong.

**`#[serde(default)]` does not reach the showfile.** A SQL read does not go through
serde, so the new column — added nullable, as the additive pass must — came back as
zero on every existing show, and the clamp would have quietly left them with a depth
of ten. Fixed with a backfill in `upgrades.rs`, which is what that module is for, plus
a `const _: () = assert!(...)` tying the literal in the SQL to the constant the rest
of the console uses, so changing one without the other is a build error rather than a
surprise a year later.

Left open: this is one setting, and the panel is shaped for more. Nothing else has
moved into it yet — the output, session and device panels still own their own
configuration, which is right while each is a page of its own and will stop being
right when the second console-level preference arrives. The preferences file has no
version field.

### 34. A show carries its plugins (done)

A plugin was a directory on one
station's disk named by `--plugins`, which is right for developing one and
wrong for everything else — a show authored with the command line's panels in
its layout degraded on every other console in the session, and installing on a
ten-station rig was ten copies.

**A `plugin_packages` roster is PERSISTED, and the bundle is an asset.** The row
names its bundle by the sha256 of the zip; the bytes go in the same
content-addressed store task 13 built for stage plans, so `fetch_from_peers`,
the digest check and the dedup were all already written. Adding the collection
needed no edit outside `pult-schema`, which is task 2's promise still holding
thirty-two tasks later.

**The digest covers the archive, not the component.** A plugin is a manifest
*plus* a component *plus* the scripts a panel loads; hashing the wasm alone
would leave two thirds of it unversioned, and a changed panel script would be
indistinguishable from no change at all.

**Stations reconcile, keyed by `(plugin_id, sha256)`.** The diff is a pure
function in `roster.rs`, so the interesting cases are tested without a station,
a showfile or a wasm engine. The action worth having a name for is `Publish`: a
row carries a display name and a stage hint as well as a digest, and editing
those must not restart the plugin. That is task 9's lesson about outputs
arriving from another direction — rebuilding a live thing for a label edit put a
redundant frame on the wire, and here it would be a plugin restarting mid-show.

**A fetch never happens inside the event loop**, for the reason task 8 recorded:
the manager awaiting something that can call back into it is how the first
version deadlocked. It runs on its own task and reports back as a message, and
the test stands up a peer that accepts the request and then says nothing.

**`Fetching` is a state, not a failure.** A station that has just joined and is
downloading is working; saying "failed" would send an operator looking for a
fault that is not there.

**A `--plugins` directory beats the show**, on that station only. Otherwise
somebody editing a plugin on a console joined to a session would silently be
running the show's build — the most confusing thing the runtime could do to the
person least able to explain it.

**Configuration is three layers**, most specific winning: the manifest, the
show's row, then `[plugins.<id>]` in the station's `preferences.toml`. Station
last because what a station overrides is what is true of that machine and no
other, and a show cannot know which console holds the key. A plugin is handed
its configuration in `init` and never again, so a change is a restart.

**The trust assumption, stated rather than left implicit.** Opening a showfile
runs the plugins it carries: no approval step, and the manifest's permissions
are granted by opening the file. The sandbox, the epoch deadline and every
permission gate still bound it; what they do not bound is a plugin that
legitimately has `data = "read-write"` and an HTTP allowlist. So the Plugins
panel prints each plugin's permissions in words, and an approval gate is a
recorded open question with the schema laid out so adding one is a field and a
status rather than a redesign.

Three bugs the tests found, in ascending order of how much they mattered:

- The disk-override flag was set after an early return that fires when the plan
  is empty — which is exactly when the only roster row is the overridden one.
  The flag was never set in the one case it exists for.
- `PUT /api/preferences` built a fresh `Preferences` from the request body,
  which would have erased every plugin's station configuration — an operator's
  API keys among them — on the next change to the history depth.
- **A station that successfully fetched a bundle never ran it.** The
  placeholder row saying "fetching" already carried the digest, so the next diff
  saw a match and decided there was nothing to do. Every earlier test either had
  the cache already warm or had the fetch fail, so none of them went down the
  path the whole change exists for. Found by writing the two-station test last
  rather than first, which is the wrong order and is why it survived that long.

Left open: install over HTTP carries no user, so it is a change nobody can take
back; nothing prunes an unreferenced bundle from the asset store, the same way
nothing prunes a replaced stage plan; and the `stage` hint groups the panel and
gates nothing.

### 35. A plugin can remember things (done)

`lifecycle.init` ran on every start and every reload and nothing survived one,
so no plugin could offer a saved macro, a remembered provider or a snippet
library. Now a manifest declares `[[stores]]`, each `scope = "show"` or
`scope = "station"`, and four calls — `get`, `set`, `delete`, `keys` — reach
them. Declaring the store is the permission: a plugin can address no store it
did not declare and no other plugin's, because the host derives where the data
lives from the plugin id and the store id rather than from anything the guest
passes.

Three decisions worth keeping, and one thing that turned out to be false.

**`scope`, not `lifecycle`.** In this codebase LOCAL means *not persisted* —
state a station holds and shares with its frontends and which does not survive
a reload. A station-scoped store is the opposite: persistent and not
replicated, a fourth combination the enum has no name for and which `identity`
and `preferences` already are two instances of. Naming the axis `scope` says
the true thing — whose data is this — and leaves `Lifecycle` alone.

**Attribution is the switch, so nothing learned what a plugin is.** The design
was going to teach `Operation::is_undoable` to exclude `plugin_data` and add a
matching filter to the History panel. Neither was needed: `is_undoable` already
requires a user and the history reads `WHERE user_id IS NOT NULL`, so a write
made with `user_id: None` is non-undoable and invisible with nothing edited in
`pult-schema`, in the oplog's SQL, or in the frontend. That made the *opt-in*
nearly free as well — a store declaring `undoable = true` gets its writes
attributed to the operator instead, so a macro the operator asked to save
undoes like any other edit while a cache does not. The gesture is kept either
way, because coalescing keys on the gesture rather than on the user. And a
write with no operator behind it stays unattributed however the store is
declared, because `ctx.userId` is absent — the rule falls out of the mechanism
instead of being a second one.

**A key's identity is its row's identity.** `PluginDatum`'s id is a UUIDv5 over
`(plugin_id, store, key)`, not a fresh v4. `create_entity` takes the id from
the value the caller supplies, so a random one would have meant two stations
each writing `macros/opening` created two rows holding the same key — not a
conflict the vector clock resolves, but a duplicate it has no reason to notice,
and a plugin reading back two values for one key. The spec said "last writer
wins by vector clock", which is only true if both stations write the same
entity.

**The WIT version bump could not work as designed, and the package moved to
1.0.** Adding an interface was supposed to take the package from `0.1` to
`0.2`, with `API_VERSION` becoming a supported-versions list. It fails, and not
because of the new import: a component's imports are stamped with the package
version, so a `0.1` guest asks for `pult:plugin/data@0.1.0` and a `0.2` host
offers `@0.2.0` — nothing resolves, and wasmtime's semver-compatible linking
cannot help because under semver a `0.x` minor bump *is* breaking. At `0.x` the
contract could never have grown without stranding every plugin already in a
showfile. So the package is `1.0.0` and the manifest's `api` is a **floor**:
same major, station's minor at least the plugin's. Verified rather than
assumed — a `1.0` component does run on a `1.1` host — and
`scripts/check-api-compat.sh` reproduces the check, because a wasmtime upgrade
could quietly change the answer.

Two smaller things the tests pinned down. Within-gesture coalescing leaves
**two** oplog rows for ten writes to one new key, not one: the first write is a
create, and `fold_into_the_gesture` refuses creates because every create in a
collection shares the `__create` path and folding two would lose a row. And
`describeChange` names ids from fixtures, cues and sequences, so an undoable
store write would have rendered `plugin data → a1b2c3 → value` until the panel
learned to call a row by its plugin, store and key.

Also settled: an earlier draft worried that every browser would receive every
plugin's store, since `frontend_paths()` is derived and has no opt-out. That
was wrong. Subscriptions are demand-driven and per collection, reference-counted
by `stores/show.ts`, so a browser gets a store only if a panel asks for it. The
real cost of choosing an entity is the showfile, the backups and the snapshot a
joining station swallows — which is what the quotas are sized against.

Left open: nothing prunes the oplog, which store writes add to and telemetry
already dominates at twice a second; there is no change notification, so a
plugin holding an undone value in memory learns about it on its next read; and
a plugin that changes its own data's shape is on its own, as any application is.

### 36. A show always has somebody (done)

Undo shipped in task 31 and did not work on a new show. `users` was a PERSISTED
collection that nothing ever seeded, so a fresh showfile had none; the frontend's
`userId` started `null`, "before anybody has said"; and `Operation::is_undoable()`
requires `user_id.is_some()`. The first change an operator made therefore carried
`Authorship { user_id: None }` and could never be taken back — not later, and not
once they finally said who they were. Three pieces of UI existed to describe that
hole rather than fix it: a toast reading "Say who you are first", a history panel
empty state saying the same, and a chip bordered in `--live` whose tooltip was
"Nobody is signed in — changes cannot be taken back". All three are gone.

**There is no no-user now.** The engine seeds a default user at the end of
`load_from_showfile`, so it happens with no browser attached — a station runs
headless, and plugins and station RPCs write too. And the WebSocket write path
falls back to that user for a socket that never identified, so the guarantee does
not rest on a well-behaved client.

**The id is a fixed constant, and that is the load-bearing decision.** A UUIDv5
over the show's id would have matched how a `PluginDatum` derives its own, but a
v5 needs the `Show` row to exist at seed time and the load path promises no such
thing for an empty showfile. The stronger reason is the frontend: it has to be
working as *somebody* before its first write, and anything it had to fetch — or
wait for the `users` collection to deliver — would leave a window in which a
change is attributed to nobody, which is the exact bug. A constant has no window.
So `frontend/src/lib/users.ts` holds it too, as it already held `USER_COLORS`
for a weaker version of the same argument, and a Rust test reads that file and
asserts the two agree. Duplication with a guard rather than duplication with a
comment; the guard was checked by breaking it.

**One per show, not per station.** `user.rs` opens by arguing that identity is
*chosen* rather than derived from the machine, because a person's desk and tablet
are both them — deriving the default from `node_id` would have contradicted the
reason the type exists, and put a login-shaped fact into a file that travels. So
two stations opening one show converge on one row.

The trap was `create_entity`: it validates, persists and inserts with **no
existence check**. An unconditional seed at every load would rewrite the row every
start, and on a second station replicate "Operator" over a name somebody chose.
The seed is conditional, and two tests hold it down — one that three loads write
no oplog rows at all, one end to end across two stations.

Left open, and accepted rather than solved: a station whose copy of the show
predates the default user, loading while disconnected, creates it concurrently
with another station's rename, and the sync layer breaks that tie rather than
intent. Bounded and self-healing — the ids match, so the worst case is a name
reverting to "Operator" and somebody renaming it again. There is no duplicate
user and no lost operation. Engineering around it would mean making the seed wait
for a session that may never come, which breaks the headless case it exists for.

Two smaller things. The seed is unattributed, like the engine's other writes, so
an operator pressing Ctrl-Z on a fresh show reaches their own first change rather
than the console's act of inventing them. And *Sign out* survives — it was a real
gesture for the end of a session — but lands on the default rather than on
nobody, and forgets the stored identity so the next visit does not resume as
whoever left.

### 37. The log has an end (done)

Nothing deleted an operation. `oplog.rs` had `append`, `since`, `len` and
`recent_by_people` and no `DELETE` anywhere in the backend, so a showfile grew for
as long as it was ever used. `history_depth` was already the number that should
have bounded it and bounded the wrong thing: the `History` command clamped its
limit to it and `recent_by_people` passed it as a SQL `LIMIT`, while everything
past it stayed on disk, invisible and unreachable.

Two facts made it a cost rather than untidiness. **The bulk of the table is not
what anybody did** — a station replaces its own row every two seconds
(`REPORT_INTERVAL`) as a SYNCED whole-row write, so it is logged: around 43,000
rows per station per day, each carrying a whole `Station` struct. And **catch-up
read the whole table**: `since` selects every row with no `WHERE` and filters in
Rust, so every reconnecting peer deserialized the entire log to find the handful
of operations it missed.

**Two retentions, counted differently on purpose.** Authored rows are bounded by
the show's `history_depth`, because that is already its promise about how far
Ctrl-Z reaches. Unattributed rows — nothing undoes them, they never reach the
history panel — are bounded by a *duration*, a station preference defaulting to an
hour. One rule over both would have broken what `recent_by_people`'s filter exists
for: at a row every two seconds, five hundred rows is a few minutes of edits. A
count for one and an age for the other is not an inconsistency: `history_depth`
counts changes because an operator counts changes, and an absence is a duration.

**The floor is the part that makes deleting safe, and it is a seq per node.**
Catch-up compares a peer's vector-clock entry for the node that *wrote* each row,
so "everything up to here is gone" is only meaningful about one node's sequence; a
single pruned-before timestamp would have compared two different kinds of thing.
`operations_since` gained its third reason to answer `None` — it already had "an
empty clock" and "replaying most of the log is a slow snapshot" — and the snapshot
path it falls back to is the one every joining station already takes. Without it a
peer behind the cut receives the surviving rows, sees no error, and believes it is
caught up.

The floor is written **before** the rows go, because the two failure directions
are not symmetric: a floor recorded for rows that were not deleted costs
unnecessary snapshots and stays correct, while rows deleted with no floor recorded
is the silent half-answer. And a floor only ever rises — `MAX` in the upsert, so
two prunes racing cannot interleave into a lower value.

**Pruning is local and never replicated.** Two stations legitimately hold
different amounts of history and each serves catch-up from what it has. Making
deletion a replicated operation would have invented a new kind of write for the
sync layer and let one station's disk pressure delete everyone's history.

**It runs on open and then every thousand appends, spawned rather than awaited.**
The engine is one actor, and this is the only place in it that issues a `DELETE`
over what can be a million rows — awaiting that would be a stalled tick, which is
a far worse failure than a log briefly too long. A flag stops a second prune
starting beside one already running, since two concurrent deletes racing on the
floor is the one way to get its ordering wrong. Driven by appends rather than a
timer because what should pace the work is how much has been written; a timer
wakes to do nothing on an idle show and still lands mid-burst on a busy one.

**The first open of a long show was measured** rather than guessed, since it is
the largest cut this will ever take and it happens at startup: a log of 25,160
rows — a fortnight of two stations' telemetry plus five thousand edits — took
**36 ms** to cut down to 500. The measurement is an `#[ignore]`d test rather than
a threshold, because a number asserted there would fail on a slower disk without
saying anything true.

**`since` was deliberately left alone.** Its missing `WHERE` looks like an obvious
win and is not: the predicate is a vector clock, so the query would be
`(node_id = ? AND seq > ?) OR ...` built per request from the asking peer's clock,
plus every row from a node that clock has never heard of. A query whose shape
depends on the number of peers, to replace a filter that is only expensive because
the table is unbounded, would be treating the symptom of the thing being fixed in
the same change. The retention bounds the table, so it bounds the read.

Two consequences worth holding on to. `HISTORY_DEPTH_MAX` now bounds what is
*kept* as well as what is read, so a larger value is a larger showfile rather than
only a longer query — its comment said "nothing prunes the log yet" and has been
rewritten. And the History panel shows its oldest entry as a boundary: the rows
past it are deleted rather than merely unlisted, and a list that simply ended
would read as a bug.

Left open at the time: nothing vacuumed the showfile, so SQLite kept the freed pages
and the file stayed at its high-water mark — a `showfile-management` question, and not
what this was paying down. **Closed by task 52**, which vacuums on open when more than
a quarter of the file is free: opening is the one moment nothing else is using it. **A station running a build without this change can
short-change a peer from a pruned showfile**, since it serves catch-up without
consulting a floor it does not know about; a session should not mix builds across
it.

### 38. A question worth keeping (done)

Task 30 made a selection a *question* about the rig — "every mover on the downstage
truss" — and then had nowhere to keep one. The types lived in
`frontend/src/lib/selection.ts`, which said so: if saved groups ever became show
data, they would move to `pult-schema` and the backend would get an evaluator beside
this one. Both have happened. `groups` is a PERSISTED collection whose row is a name
and a `SelectionQuery`, and nothing outside `pult-schema` was edited to make it
replicate, persist, appear in `data.ts`, or reach a plugin.

**A group stores the question, not the answer.** Resolving it reads the rig as it is
at that moment, so a fixture patched this afternoon is in this morning's group with
nothing re-saved, and a deleted one leaves it without anything having to prune. That
is the whole reason task 30 made a selection a query in the first place, and storing
the ids would have thrown it away at the moment it finally mattered.

**The evaluator is written twice, and the price is a checked-in corpus.** The
frontend re-evaluates on every change to the query, and a box or a cone dragged
across the rig changes it per frame — evaluation is on the interaction path, and a
round trip per frame is not available. So `evaluate` exists in `pult-schema` and in
`selection.ts`, and `testdata/selection-queries.json` holds one rig and 21 cases that
both test suites read. A case that disagrees fails on the side that is wrong, at the
commit that made it wrong. It is the arrangement `model/effects.rs` and
`frontend/src/lib/effects.ts` already had for the same reason.

**The trap was `Manual` order.** "Whatever order the operator dragged into" lived in
a Svelte store *beside* the query — deliberately, since an in-flight drag is not a
fact about the show. A group has no store behind it: it is read on a station that
never saw that drag, so a group saved left-to-right would have come back in patch
order everywhere else. `SelectionOrder::Manual` now carries the ids, `asSavedQuery()`
bakes the hand order in on the way out, and the evaluator takes `previous:
Option<&[Uuid]>` — `None` means "use what the query carries", and an *empty* hand
order is not the same as no hand order. That distinction is a corpus case, because it
is exactly the kind of thing that is right for a month and then quietly wrong.

**Resolving is a read, so it is a station RPC and not a command.** A
`#[pult_command]` mutates an entity and writes an operation; asking what is in a
group must not appear in anybody's history or undo stack, and a test asserts the
oplog length is unchanged across five resolves. That put a read in `api/rpcs.rs`,
whose header said these were "calls against LOCAL state" — the honest reframe, now
written there, is that these are the calls that *answer* rather than *change*.
`LocalRpcDeps` gained an engine handle to do it.

**And it is called `selection.resolve`, not `group.resolve`.** The command line's
parser checks RPC prefixes before collection names, so an RPC named `group.*` takes
the word `group` out of the grammar: `group 1` parsed as an unknown command on the
`group` RPC. **An RPC's prefix is a reserved word in the command line**, and naming
one after a collection deletes that collection's spelling. Worth remembering the next
time an RPC is added.

The backlog guessed that `group 3 at 50` came free from introspection. It did not:
`fixture` is a keyword in `parse.rs` and `group` had to become one too.
`Command::Select` now carries a `SelectTarget` — a range of the rig or one group —
and either word switches what a bare number counts, so `fixture 1 thru 5 + group 2`
composes with no second code path. Generic entity addressing did give
`rename group 1 "Movers"` for nothing.

**A selection effect can carry a query.** `group 3` on its own hands the browser the
group's *question*, so what the command line leaves is exactly what clicking the
group in the panel leaves — a live selection rather than a photograph of one. Mixed
lines (`fixture 1 + group 2`) resolve to ids instead, because a group's own clauses
may narrow or subtract and appending them would narrow the whole line. `at` needs the
ids either way, which is the one thing `selection.resolve` is called for.

Left open: a group cannot appear *inside* a query (`Term::InGroup`), which would give
live composition and needs cycle detection and an answer for deleting a referenced
group. Recall-then-refine covers the workflow; nothing here forecloses the term.

### 39. How much, rather than what to (done)

Every write was absolute. There was no way to say "ten percent brighter", only "at
62%", and the thing that had kept it that way was not the arithmetic but the
question of *where* a relative write becomes an absolute one. On the client it is
racy in exactly the case that matters: two operators reaching for one fader read
the same number, compute the same destination, and one of the two nudges is lost.

**Resolution happens at the front door and nowhere else.** `resolve_relative` runs
at the top of the `EngineCommand::Set` arm, before `authorship.previous` is read.
Everything below it — the apply, the oplog, the broadcast, `sync.broadcast_synced`
— is code that has never heard of the verb. That one placement is what buys the
whole property list: `previous` is the absolute before, the log holds a
destination, undo reverses it by writing `previous` back, and **a peer receives the
number rather than the delta**. It has to: a peer adding ten percent to whatever it
was showing would part company with the station that sent it on the first press.

The verb is `__by`, beside `__create` and `__delete`, so it arrives over the
existing `Set` message and needed no new protocol, no new host function and no new
permission. `data.set(path + "__by", delta)` is a relative write from a plugin, and
`.by()` on both accessors is the same thing from Rust or the browser.

**Two shapes, and the second one names a collection.**
`[table, ref, field, "__by"]` is the primitive: relative to what that field says.
`["programmer_values", "__by"]` with `{fixtureId, parameterKind, by}` exists
because the programmer's ordinary case is *not already holding the key* — `at +10`
on a light nobody has touched has no row to name, and what it has to be relative to
is then what playback is showing rather than a row that does not exist. So the
engine names one collection for a reason of its own. That is a real cost and it was
taken deliberately: the rule it looks like it breaks is "adding a collection needs
no edit outside pult-schema", and it does not break that — a test nudges a
`speed_masters` field, which the resolver has never heard of, to keep it honest.

What it resolves against is task 14's stack **read rather than re-implemented**:
the programmer's own value where it holds the key, `Fixture::live_values` where it
does not, and the fixture type's `default_value` where nothing has ever driven the
parameter. There is no second priority rule anywhere in this.

**A shape refuses.** `Overlay` holds a key as either a value or an effect, never
both, and nudging a shape would have to mean moving its offset — a different
feature wearing the same word. So does a switch and so does a line of text:
`ParameterValue::nudged` lives in the schema and says no by name, because quietly
doing nothing is worse than an error an operator can read.

**The trap was integers.** `nudge_json` first tried to answer `4500.0` for a
`fade_in_ms` of 3000 plus 1500, and `u64` will not take a float — a nudge on a
timing field failed at the patch rather than at the arithmetic. An integer field
stays one.

`programmer_entry_id` moved into `pult-schema`, where `ProgrammerValue`'s doc
comment already explained why the id is derived. There are now three
implementations of it — the frontend cannot run Rust and the plugins workspace
builds guests for `wasm32-wasip2`, which the console's schema does not belong in —
and all three are pinned to the same two literal examples, so any change to one
fails two suites.

The command line gained a sign rather than a word: `at 10` and `at +10` are
different commands, and `Level::To` / `Level::By` keeps them apart from the parser
down. `+10` is one token — the tokenizer only splits a *lone* sign off — so the
sign is read off the number's text, which is the sort of thing that is right for a
month and then quietly wrong. And the natural-language plugin needed no change at
all: it speaks by emitting command-line text, so "a bit darker" is now `at -10` and
the audit trail stays one grammar deep. That is `nl-show-context`'s option (b),
answered without giving the model any show data.

Left open: no fan, no multiplying sibling, and no relative value stored in a cue —
that last is tracking, which is its own design.

### 40. Four flaky tests, and one of them was the console (done)

`cargo test` failed about one run in three, in a different place each time. None of
it was flaky code in the usual sense; three were tests lying about their isolation,
and the fourth was the console giving a wrong answer that only a busy machine made
visible.

**A process has one environment.** `StationStore::open` read `PULT_PLUGIN_DATA` at
open time, and two stations inside one program cannot each have their own that way —
whichever set it last decided for both. `stores.rs` had already met this and worked
around it with a `OnceLock`, complete with a comment that a file per test would be
"a race over one variable rather than the isolation it looks like". Worse than the
flake: `plugins.rs` starts two stations and only one set the variable, so the other
opened the **developer's real `plugin-data.db`** and wrote to it. `Config::plugin_data`
now names the file, the way `showfile` and `plugin_dirs` already do, and the
environment variable is the fallback for a station started from a shell.

**A test that samples a fade has to sample it early.** The node sim's timed-set test
started a 400 ms fade, slept 200 ms and asserted the level was between the ends. A
saturated machine spends longer than that between the sleep and the read, so the
fade had finished and the assertion read "it jumped" when it had done nothing of the
kind. Three seconds, sampled a sixth of the way in: two and a half seconds of
overrun would now be needed to fool it. The test's own doc comment had said "a three
second fade" all along.

**Connecting is not free on a loaded machine.** Eighteen stations come up in
`roster.rs`, and a connect to a listener whose accept queue has backed up times out
rather than being refused — `ETIMEDOUT` on `127.0.0.1`, arriving as a panic in
whichever test was unlucky. The HTTP helpers are now as patient about connecting as
`eventually` already was about state, with a two-second connect timeout so a dropped
SYN is retried in a moment rather than after the operating system's minute.

**And the one that was not a test problem at all.** The same load made a station
fail to fetch a plugin bundle from a peer, and what it told the operator was *"no
station in this session has the bundle"* — because `fetch_from_peers` folded a
transport error into the same `continue` as a peer answering 404. Those are opposite
diagnoses: one sends you to install the bundle somewhere, the other sends you to the
network. `Fetched` now says which, and `begin_fetch` **asks again** when somebody
could not be reached, four times backing off from a quarter second.

That retry is a real behavior change and worth stating plainly: nothing re-drove a
fetch, so a station that came up while a peer was still loading its own show had a
permanently failed plugin until the roster changed again. Only an unreachable peer
is worth asking twice — peers that all answered "no" will go on answering no.

The trap in writing it was that `break` left the *previous* attempt's message in
place, so a fetch that ended in "nobody has it" reported "could not reach one
station". Every arm sets the answer before deciding whether to go round again.

Reviewing that retry turned up the thing underneath it. **Every station publishes
its own row into `stations`**, and there were two `peer_addresses`: the one in
`api/rest` filtered self out, and the one in `infra/plugins` did not — while its doc
comment said "the other stations". So a fetch asked *itself* for a bundle it had
just established it did not have, spending a round trip to be told 404 by its own
HTTP server. Harmless-looking until the retry, which made a self-ask that failed
under load cost four attempts instead of one, and which is what put "could not reach
1 station" in front of an operator about their own console. There is now one
`peer_addresses`, in `assets.rs`, and both callers use it.

Three smaller things from the same reading. The constant's comment said "under two
seconds" for backoffs summing to 3.75; it sleeps after the last attempt no longer,
since there is nothing left to wait for; and an `Err` from `fetch_from_peers` is
this station's disk failing to store what came back, not a network, so it stops
rather than asking the same disk the same question four times.

The retry is held by a test that fails without it: a peer that drops the first
caller's connection and serves properly after. Closing a connection before any
response is a transport error rather than an answer, which is the shape of the real
thing and costs milliseconds rather than the ten-second timeout that black-holing
the port would have.

### 41. Where a parameter rests (done)

Nothing in the console ever put a parameter back. `emit()` merged each tick's changes
onto the map a fixture already had and no path ever wrote one back down, so a look
built by a sequence outlived the sequence, and clearing the programmer on a fixture
nothing had touched landed on a hardcoded zero of the right shape. `default_value`
had been sitting on every parameter since the node protocol arrived — derived from
what the device said about its own ports — read only by the connectors, and only as a
fallback for a key that was absent.

**The home value.** A parameter's own resting place: the fixture's `home_values`
override if it has one, and its type's `default_value` otherwise. Resolved once, in
`pult-schema`, because three callers wanted it — a relative write starting from
nothing, sending a selection home, and the programmer letting go of a key nothing was
under. No TypeScript twin: `fixture-groups` pays for two evaluators because a cone
being dragged re-evaluates per frame, and nothing here is on that path. The values
panel still carries a type's `default_value` per row, but that is a display fallback
for an empty readout rather than an answer about the rig.

The override is PERSISTED and on the *fixture*, not the type. A house light that
comes up when nothing is controlling it is a fact about this rig, and a type is
derived: the node describes its ports again, the console rebuilds it, and an override
living there would go with it.

**`__home`, a third path verb.** `["programmer_values", "__home"]` with
`{fixtureId, parameterKind?}`, beside `__by` and resolved in the same place — the top
of the `Set` arm, before `previous` is read — so the oplog, the broadcast and every
peer see ordinary absolute programmer writes. Omitting the kind means every output
parameter of that fixture, enumerated by the station, which is what lets the command
line's `home` and the natural-language plugin ask for it without reading the rig. The
same argument `relative-values` made for `at +10`.

One verb is several writes, which the `Set` arm did not previously allow: it now
resolves to a `Vec` and loops. And when a user's single request expands to more than
one write, the engine mints a **gesture** so one Ctrl-Z takes back the whole fixture
rather than one parameter of it.

**Off, and the change underneath it.** `Sequence::off` was the easy half. The hard
half was that `go_next` wrapped to `None` at the end of the list, so "the operator ran
out of cues" and "the operator turned it off" were the same state and playback could
not tell them apart. **Go at the last cue now stays on the last cue** — a breaking
behavior change, and the better one: the comment at `playback.rs:283` had always
wanted a light not to go dark for want of cues, and leaving the last cue *active*
does that honestly, where leaving the values behind under a cue marked inactive did
not. A second SYNCED field saying "off" would have been two fields encoding one thing.

**What a release releases** is read from the show, never remembered: the parameters
any cue of that sequence captures, minus those a cue of another live sequence
captures, minus those the programmer holds. The tempting alternative — remember what
this sequence has actually written since it went on — is per station, and a console
that joined at the interval would release less than the one that ran act one. That is
two rigs with no way back. Reading the cues is stateless, identical everywhere, and
right for the same reason: a parameter no cue of any live sequence captures is a
parameter nothing is driving. It errs conservatively in both directions — a cue that
never ran still contributes, and a parameter another sequence merely *could* drive is
left alone.

**How long it takes** is `Show::home_fade_ms`, PERSISTED, zero by default so nothing
an operator was used to changed. Show data rather than a station preference, against
the first instinct, because `types/show.rs` had already written the argument for
`history_depth`: a station default that keeps applying lets two stations give
different answers about one show. For undo that is a disagreement; for a rig two
consoles are both driving, it is one the audience can watch. The station preference
decides what a *new* show starts with and then stops mattering.

Three things fell out of the reading. `zero_like` is gone, and with it the console's
last guess about where a parameter belongs; where nothing can say — a fixture whose
type has gone — a cue now lands rather than fading from a zero nobody vouched for.
`parameter_key` moved into `pult-schema` beside `programmer_entry_id`, because the
home resolution is the fourth thing that needed it and three spellings of one key was
already one too many. And `home_values` needed a showfile upgrade of the same shape
as `history_depth`'s: the additive pass adds a column nullable, and a JSON column read
as NULL is a parse failure rather than an empty map.

### 42. Four things left open (done)

Not a feature but a sweep: the four "left open" notes the last three changes wrote
down, closed together because each was one decision that had already been argued and
deferred rather than a design nobody had started.

**A cue fades two ways.** `Cue::fade_out_ms` and `ParameterCapture::fade_out_ms` had
been declared since cues existed and read by nothing; task 41 explicitly declined to
say what a cue *out* time meant. It means the classic split: a capture takes the out
time where its destination is below where it starts, and the in time otherwise, with
a capture's own time beating the cue's on each axis independently.

Two decisions inside that. **Zero out means "this cue does not split its fade"**,
not "snap" — an unset field cannot become an instruction, or every show ever written
would start slamming its levels down. And **only a value with an order can be coming
down**: `Float` and `Int`. A color has three orders and no agreed way to rank them,
a relay has none, and a fixture whose parameter changed kind mid-show is a mistake
rather than a direction — all of those take the in time. A color fading to black
*looks* like a fade out, and treating it as one would be the console inventing a
ranking to give some cues a time nobody asked for.

The cost, found by a test rather than by reading: `a_cue` in the engine tests carried
`fade_out_ms: 3000` from before the field was inert, so `an_intensity_cue(_, _, 0)` —
a cue asking to snap — began taking three seconds to come down. Data written when a
field meant nothing is data that means something now, and the fixture was the thing
that was wrong.

**Where it rests, from where it is.** `["fixtures", "__set_home"]` with
`{fixtureId, parameterKind?}`, the fourth path verb and the exact inverse of the
third: `__home` sends a parameter to where it rests, this makes where it rests be
wherever it is now. Which is how an operator actually sets a house light's — aim it,
look at it, keep it — where the Home column in the patch panel wants a number typed
in about a light that is already right in front of them.

A verb rather than a plain write to `home_values`, for the reason `__home` is one: a
browser could read `live_values` and write the map itself, and the command line and a
plugin with no data access could not. The whole argument of `__by` and `__home` is
that a caller able to *act* should not have to be a caller able to *read the rig*.
One write of the whole map, because `home_values` is one JSON column and taking a
fixture should be one Ctrl-Z. A parameter putting nothing out is not taken — refused
by name when it was the one asked for, quietly skipped when the whole fixture was.

**A station that gave up asks again.** `plugin-fetch-retry` left a fetch failing
permanently until somebody touched the show, which meant the console holding the
bundle walking in five minutes late changed nothing and the operator's move was to
edit the roster until the reconcile ran — a workaround for a show that was never
wrong.

What re-drives it is **somewhere new to ask**, and nothing else. The manager watches
`stations` beside `plugin_packages`, compares the peer *addresses* against what it
last saw, and re-drives only failed fetches and only on growth. A station leaving is
not new information; neither is a heartbeat, which is why the filter is in the
watcher rather than the handler — a station row carries cpu, memory and a timestamp,
and waking the manager for each of those per console per second to learn nothing is
the version of this that would have been worse than the bug. No timer, because a
station that is not there will not be there in thirty seconds either, and a session
has as many re-drives in it as it has consoles arriving.

It does not contradict `ASK_PEERS_TIMES`' "an answer is an answer". That rule is
about asking *the same stations* twice inside one fetch. A station that was not there
has not answered.

**A plugin can be told.** `plugin-datastores` left a plugin holding a value in memory
learning about an undo on its next read, which for anything cached is never.
`store.subscribe(store)` closes it, delivered through the **existing**
`lifecycle.on-update` as `[store, key]` with a null value for a key that was
forgotten — one token space with `data.subscribe`, so a plugin that uses both tells
them apart the way it already does.

Built on the engine's broadcast rather than a hook in `show_store_set`, which is the
decision that matters. A hook would see only this station's guest writing — exactly
the case a plugin does not need telling about — where the broadcast also sees an
operator's undo, another station's copy of the same plugin, and a showfile catching
up. So a plugin hears its own echo, which is easy to ignore because it knows what it
just wrote, and hears the three things it could not otherwise learn at all.

The mechanical wrinkle: a `plugin_data` row is a UUIDv5 over `(plugin, store, key)`
and that is one-way, so a field write broadcasting `plugin_data/<id>/value` says
nothing about which key it is. The subscription task keeps `id -> key`, seeded at
subscribe and kept up as rows arrive — which is also what lets a *delete* report the
key it was, since by then the row is gone. A create or delete broadcasts the whole
collection, so those are a diff rather than a lookup.

A station-scoped store hands back a dead token: this machine's file, this plugin its
only writer, nothing to report. Said with a token rather than an error, the way
`data.subscribe` answers a plugin with no data permission.

**And the contract moved to `pult:plugin@1.1.0`** — the first exercise of the floor
rule task 35 went to 1.0 for. Adding a function to an imported interface is
additive; a plugin built against 1.0 never calls it. That claim was checked rather
than trusted, and not with the synthetic bump `check-api-compat.sh` performs: the
reference plugin was built from the previous commit in a throwaway worktree, its
imports confirmed as `pult:plugin/data@1.0.0`, and run against this station. It comes
up Running. `store-probe` is the one manifest that moved its floor to `1.1`, because
it calls the new function and a 1.0 station could not serve it — which is what a
floor is for.

### 43. A show with a size, and a tick that says what it cost (done)

Task 29 measured what a tick costs and found a real bug doing it. Three years of
that work survived as a table in this document and nothing else: the rig was ad-hoc,
the instrumentation was added to get the number and taken out again, and the only
show anybody could start in one command had five fixtures in it. `multithreading` is
judged entirely on numbers, so it needed both back before it could begin.

**The demo has sizes.** `scripts/demo.sh --size small|big|huge`. `small` is the
hand-made show and the default, so every existing invocation seeds exactly what it
did before; `big` and `huge` add a generated rig on top — 500 or 2000 six-channel
heads addressed across as many universes as they need, a stack of cues over several
sequences, and effects left running so the station does not settle.

Two shaping decisions. **A cue captures a slice, not the rig**: 300 cues times 2000
fixtures is 600,000 captures, which measures JSON rather than lighting, and a real
cue stack does not touch everything in every cue either. And **the fixtures are
placed**, because half of a tick is what leaves the console once something has moved,
and because a rig with no positions draws nothing in the panel most likely to be the
reason somebody wanted a big rig.

**Seeding stayed on the WebSocket API.** `demo-seed.mjs` says in its own header that
nothing in it is privileged and that this is the point, and a 2000-fixture seed is
the largest exercise of the write path anything in this repo performs — worth more
than the time it costs. What changed is that writes go in flight together through a
bounded window of 64 rather than one awaited round trip at a time. Bounded, because
the engine is one actor behind a channel 256 deep: firing two thousand writes at once
does not go faster, it fills the channel, and the backpressure then arrives as a
per-request timeout on writes that were only ever waiting their turn. A `huge` seed
takes 43 s in release, 119 s in debug. `--keep` exists so nobody pays it twice.

**A station publishes what its own tick costs**, in the `stations` row beside
`cpu_percent` — which answered `system-stats-panel`'s open question (extend the row,
or a new LOCAL stats collection?) in favor of the row, on the grounds that a station
is already the sole authority on its own numbers there. Accumulated into relaxed
atomics by the engine and drained by the reporter every couple of seconds, so a
figure always describes the window just gone. Six nanoseconds a tick, measured, which
is what "measuring does not change what it measures" had to mean.

**Two figures, not one, and this is the finding.** The tick has two halves that scale
differently: computing what playback wants, and everything else — reading the show it
needs, then applying the result as one write, one broadcast and one output push per
fixture that moved. Task 29 put the split at roughly one to three. It is far past
that:

| Rig | Tick | Worst | Playback | Share of tick | CPU | Ticks/2 s |
|---|---|---|---|---|---|---|
| small — 5 fixtures | 0.42 ms | 1.00 ms | 0.03 ms | 7% | 3% | 52 |
| big — 505 fixtures, 4 stacks up | 10.6 ms | 12.2 ms | 0.20 ms | 1.9% | 55% | 80 |
| huge — 2005 fixtures, 12 stacks up | 65.2 ms | 70.0 ms | 0.73 ms | 1.1% | 115% | 30 |

Release build, this laptop, every sequence driven to a cue carrying an effect. At two
thousand fixtures **playback is one percent of the tick** and the other ninety-nine is
the engine around it. A single figure would have credited all of it to playback and
sent the next optimization to the wrong code.

**And a third counter, added afterwards for one run, says where that ninety-nine
actually goes.** Not where this entry first assumed:

| Rig | Whole tick | Reading the show | Computing | Applying |
|---|---|---|---|---|
| huge — 2005 fixtures | 35.2 ms | **33.8 ms (93%)** | 0.07 ms (0.2%) | 2.2 ms (6%) |

`playback_tick` calls `read_collection` six times — fixtures, cues, sequences, fixture
types, programmer values, speed masters — and each one clones the collection out of
`ShowState` as `serde_json::Value` and then deserializes it whole into a `Vec<T>`. Two
thousand fixtures go through that forty times a second. **Applying the effects is six
percent of the tick; reading the show to compute them is ninety-three.**

That is the correction worth having before `multithreading` starts, because it says
the work is not threads: parallelising a render that costs 0.07 ms would win nothing,
and the cheap win task 29 named — `emit` cloning a fixture's whole `live_values` map —
is in the six percent. The engine re-deserializing the show at 40 Hz is the cost, and
it is not a concurrency problem at all.

**Mean and worst, because the tick has a budget.** An average over a couple of seconds
answers a different question and hides an overrun happening several times a second.
The `huge` row is ten times over its 25 ms budget and the failure is still the graceful
one task 29 described: 30 ticks in a two-second window instead of 80, so the picture
loses smoothness, and nothing loses correctness, because a value is computed from the
wall clock rather than accumulated from the last one.

**"The tick" is `playback_tick`, and the definition is load-bearing.**
`push_output_config` and `flows_tick` share the timer arm and are outside the number.
Not because they do not cost anything, but because they run *whether or not playback
had work* — so a number including them would make every timer firing a tick, and "this
station is not ticking" would stop being a state anything could report. Which matters,
because a settled show stops ticking and a window with no ticks in it publishes
**nothing rather than zero**: zero reads as "instant" when what happened is that
nothing happened. That distinction is why the field is an `Option<TickCost>` rather
than a struct of zeroes, and it is what a station taken off has to be able to say
instead of republishing the last figure it managed to measure.

The trap, found by a test that was wrong before the code was: "settled" means no
playback work *and* nothing written since the last tick. A write bumps `state_version`,
so exactly one tick runs after it to reconcile. A console being programmed therefore
reports a cost; only one left alone reports nothing.

What this number is not, said here because it is the way it will be misread: it is
what *playback* costs, not what the process costs. That is `cpu_percent`, in the same
row, which is why `--measure` prints both and says so underneath.

**No CI budget.** The backlog asked; the answer is not yet. A threshold needs a number
that holds still, shared runners do not give one, and a gate that flaps gets disabled,
which is worse than no gate. The A/B above is the shape of the problem: two *identical*
runs of `huge` varied by more than a percentage point of CPU and fifteen milliseconds
of tick. Revisit once `multithreading` has moved the numbers and we know how stable
they are.


### 44. Values as functions (done)

Task 43 measured a tick and the number came back wrong-shaped. At 2005 fixtures a
tick cost 35.2 ms, and of that **33.8 ms was reading the show, 2.2 ms was applying the
answer, and 0.07 ms was computing it**. The conclusion written down then was that the
tick was not a concurrency problem. It was not a *computation* problem either. It was
that the answer became state.

The console evaluated a fade forty times a second and stored the result in
`Fixture::live_values`, and every one of those samples was then read, written,
versioned, broadcast and read again. Stop storing it and 99.8% of the tick goes with
it, along with the reason for the engine to have a tick at all.

**A fade was already an object.** `RunningFade { from, to, t0, duration_ms, easing }`
anchors in absolute console milliseconds and needs nothing else to be evaluated;
`RunningEffect` is the same shape. One output path already took that offer — an
OpenHaunt node advertising `transitions` is handed the description and left to it, so
a three-second fade leaves the console as one message instead of a hundred and twenty.
This change is that offer taken everywhere.

**What the numbers came to**, on the same machine, `--release`, `--size huge`:

| 2005 fixtures | before | after |
|---|---|---|
| whole | 35.2 ms per tick, 40 Hz | **2.86 ms per output frame**, 34 Hz |
| reading the show | 33.8 ms | — |
| applying it | 2.2 ms | 0.26 ms (emitting) |
| computing it | 0.07 ms | 2.60 ms (evaluating) |
| updates to a connected browser | thousands a second | **0 in four seconds** |

The evaluating figure went *up*, and that is not a regression: the old 0.07 ms rendered
only what had moved since the last tick, and the new 2.60 ms works out every parameter
of every patched fixture from scratch, every frame, plus assembling twenty-four
universes. Paying it thirty-four times a second instead of paying thirty-five
milliseconds forty times a second is the trade. Eleven percent of the frame budget
against a hundred and forty percent of the tick budget.

The last row is the one an operator feels. A cue on a 2000-fixture rig used to put a
few thousand messages a second onto every connected console; it now puts none at all,
because nothing about the rig changes while a fade runs.

**One evaluator, compiled twice, and no TypeScript twin.** The arithmetic moved to
`crates/pult-render` — `serde` and `uuid` and nothing that touches an OS — and is
linked natively by the station and compiled to `wasm32-unknown-unknown` by
`crates/pult-render-wasm` for the browser. This is a *second* wasm toolchain: the
plugins are `wasm32-wasip2` components run by wasmtime on the host, which is the wrong
tool entirely for code that has to run inside a tab.

The alternative was what `fixture-groups` did for `SelectionQuery`: write it twice and
hold the two together with a corpus. It was declined, and the reason is the size of the
surface and the shape of the failure. Easings, curves, step lists, spread, phase,
direction, width, master rates, priority, home fallback and split fades are an order of
magnitude more than a selection query, and a drift between them shows up as the screen
disagreeing with the lamps — which an operator cannot work around and may not notice
until it matters. What is guarded instead is that the two *compilations* agree:
`testdata/driven-values.json` is 47 cases read by a native Rust test and by a vitest one
that loads the wasm build and asks it the same questions.

**A landed fade stays.** `live_fades` stopped meaning "in flight" and started meaning
"what is driving this parameter", including the fades that have arrived. That follows
from the removal rather than being a decision beside it: once nothing stores the number
a fade landed on, the finished fade is the only thing that remembers it, and evaluating
one gives exactly that constant. An effect that stops without anything taking its key is
*parked* the same way — a fade of no length at the value it was showing — because
stopping a chase should freeze the look, which is what leaving the number in a map used
to do by accident.

**Connectors own their rate; the engine pushes the show.** `OutputPlugin::send` gained
a moment and lost the assumption that somebody had already computed the values. Each
connector holds the last patch it was pushed and draws its own frames out of it — the
DMX family at 40 Hz while anything is moving and at its 800 ms keep-alive when nothing
is; an OpenHaunt node told once. The engine pushes when the *show* changes, which after
this change is the only kind of change there is.

**The 25 ms timer went, and what replaced it is a deadline.** `ShowEngine::run` now
sleeps on the soonest thing it actually has to do — a follow cue coming due, a *Watch*
node wanting a sample — and on nothing at all when there is neither. A settled station
and a station running a chase are now the same amount of work: none. The one thing that
still samples is edge detection, which cannot be done from a function; it was already
gated by a `watched` set and is now *proportional* to it, so a graph watching one lamp
of two thousand costs one evaluation a sample rather than two thousand thrown away.

**The browser has to learn the station's clock, and say when it has not.** This is the
one genuinely new mechanism the change needed. The objects are anchored in console time,
so a page evaluating against an unadjusted `Date.now()` runs every fade out by however
wrong its own clock is — and does it silently, because every individual value is
plausible. The offset is estimated the way a round-trip time is, kept as the best of
five samples, and maintained rather than taken once, because clocks step. The rule that
makes the failure visible rather than silent: **a client with no offset yet presents
nothing**. `consoleNow()` answers `null`, and a panel shows a gap.

**What stayed state.** `Fixture::live_values` did not become nothing; its two halves
were separated. What a device *reported* — a contact, a temperature, a humidity — is
now `sensed_values`, and it stays SYNCED for the reason it always was: the wire it came
off is attached to this station and nobody else can work it out. Driven outputs are
functions of time; sensed inputs are facts the console was told. Removing the old field
rather than deprecating it was deliberate — an unwritten `live_values` would have left
every reader compiling and silently seeing nothing move, where a removal makes the
compiler and `svelte-check` produce the list of things to fix.

**What a tick cost became what a frame costs.** The published figures moved from the
engine to the output frame, one entry per connector, keeping the mean and the worst and
the rule that a window with no frames in it reports **nothing rather than zero**. Per
connector because their rates are their own: Art-Net at 40 Hz beside a node told once
are not two samples of one number.

**The trap, for whoever is next.** The show clock advances monotonically from one wall
reading, so `tokio::time::pause()` does not fast-forward a fade. A test that needs one
to advance has to let real time pass or drive `Playback` directly. Several tests here
run a short fade in real time for exactly that reason.

**And one bug found while verifying it, fixed here because it was in the way.**
`scripts/demo.sh --two` could not sync at all on this machine: the two stations
discovered each other over mDNS, joined the session, and never connected.
`infra/session/mod.rs` took `info.get_addresses().iter().next()` — and that is a
`HashSet`, so it was not the first address the other station advertised but whichever
the hash order gave, differently on different runs. Half the time that was a
link-local `fe80::` address, which cannot be dialed at all: it is only meaningful
together with the interface it was learned on, and mdns-sd does not say which that was,
so the `SocketAddr` built from it carries no scope id and the connect fails with "No
route to host".

Two halves to the fix, because ranking alone would still be a guess. `reachable_at`
orders what was advertised by how far it reaches — the network, then the segment, then
this machine — and drops what cannot be dialed rather than ranking it last, since
spending a timeout on it only delays the address that was going to work. And
`sync::dial` works *down* that list with a two-second budget each, because which address
reaches a given machine is not something either end can know on its own.

And the half of it that was not about addresses at all: `Join` used to answer `Ok`
before the dial had been tried, so a session that could not be reached was one the UI
said had been joined — the Sessions panel has had a toast for that since it was written
and it could never fire. It waits now, and answers what happened, naming every address
it tried. Safe to wait on despite the deadlock the sync manager is careful about: that
manager spawns the dial and goes on draining its channel, so nothing the session actor
waits for is waiting on it. Bounded at three seconds across every candidate, split
between them, because somebody is on the other end of the answer — an answer that
arrives after the caller has given up is the same as no answer.

### 45. GDTF (done)

A fixture type was derived data. An OpenHaunt node describes its own ports and the
console builds a type from that; the demo seed writes a few by hand; the editor lets
somebody type one in. Nothing else could make one, which is why the rig view drew every
beam at the same hardcoded angle and why `stage.ts` carried a `PAN_TRAVEL = 540`
constant that is right for no particular head.

GDTF is the same idea as a file. This task reads one, writes one, and grew the schema
by what a real fixture definition turns out to contain.

**`crates/pult-gdtf` is a format library and knows nothing about this console.**
`quick-xml`, `serde`, `zip`, `uuid`, `thiserror`, and no pult crate — which is what
lets it be tested against other people's files with no station anywhere near it. The
translation into the schema lives in `crates/pult-backend/src/infra/interop/gdtf/`,
where it can be tested against a show. It writes as well as reads, and that is the
reason it exists rather than a crate off crates.io: `gdtf` 0.3.0 reads and cannot
write, and the console exports its own types.

**A mode is a detail of addressing; the parameter list is what the light can do.**
`FixtureType::dmx_modes` holds a layout per mode — a footprint per DMX break, and per
channel the parameter it drives, which break it is in, its one to four byte offsets,
its default at its own width, and its named ranges. `FixtureAddress::Dmx` grew from
`{universe, address}` to `{mode, breaks}`, because a fixture with a separate dimmer
break sits in two spans that need not be in the same universe, and because universe 1
address 1 does not say what the bytes mean until the mode does.

**A type with no modes still has one, computed rather than written.**
`FixtureType::mode` builds an implicit `"Default"` from the legacy `Dmx { channel }`
bindings where any parameter still carries one, and from parameter order otherwise —
one byte each, three for a color, in the order the connector used before layouts
existed. Computed and not a load-time rewrite, and the reason is the SQLite read path:
`from_columns` reads each column on its own and unwraps, so a deserialize-time rewrite
would never see the other columns it needs and a NULL one would panic. `ParameterBinding::Dmx`
therefore survives as a read-only legacy variant that new code never writes, and every
showfile, every demo seed and every peer written before this opens unchanged.

**Migrations, in the three places this codebase has learned they go.**
`FixtureAddress` and `ParameterDefinition` grew hand-written `Deserialize`s that accept
the old shapes, because both are JSON columns with nothing to alter. The seven new
non-`Option` columns on `fixture_types` got a row in `upgrades.rs`, because the additive
pass adds a column nullable and `from_columns` panics on a NULL one. And both are
tested by loading the old shape rather than trusted, because an `Option` column that
fails to parse becomes `None` without an error.

**A color is one parameter and several channels.** `ColorAdd_R`, `_G`, `_B`, `_W`,
`ColorSub_C` and the rest are all the fixture's color; a reader that made three
parameters would give an operator three faders where every other console gives a
picker. So `ParameterDefinition::emitters` carries the dies, each channel of a mode
names the one it drives, and `pult_render::color` gets from the one to the other —
compiled twice like the rest of the evaluator, and held to its native half by
`testdata/color-mix.json`. RGB passes through, white and amber and lime take the
largest multiple of their own measured color that fits under the target, CMY is one
minus the component each flag removes, and `ParameterValue::Color` grew an `overrides`
map for the head whose white is warmer than its file says.

**Where the browser had to be given the answer rather than work it out.** The packed
frame is four floats per parameter, and a map of per-emitter levels does not fit — so
`pult-render-wasm` gained two exports beside `evaluate`, `color_overrides` and
`emitter_levels`, for the color control alone. Widening the stride would have made
every frame of every rig pay for a panel open on one screen.

**The file is the record; the row is a reading of it.** An imported `.gdtf` is kept
whole in the asset store and `FixtureTypeSource::Gdtf` points at it by sha256, so a
later version of this console reads more out of the same bytes rather than asking
anybody to download anything again — and `GET /api/export/gdtf/{id}` hands back the
archive byte for byte. A type the console made for itself exports as a generated file
instead, deliberately minimal: inventing a beam angle or a weight would be writing a
lie another console would then act on.

**And it is never rebuilt behind the operator's back.** `FixtureTypeSource` exists for
one reason: `fixture_type_from` runs again whenever a node re-describes itself, and
doing that to an imported type would throw the file away.

The GDTF Share is behind a login that lives in the station's preferences and never in
the show — a showfile travels, and a password in one travels with it. Three things
about it are worth having written down. **Its login answers 200 with an HTML page when
the credentials are wrong**, so success is decided by the body and never by the status.
**Its list is tens of megabytes and unfiltered**, so it is fetched once, cached in
memory and beside the preferences, searched locally, and re-fetched daily or on demand.
**Its session goes idle after about two hours**, so an unauthorized answer logs in again
and retries once — once, because a second refusal after a fresh login is not something
retrying fixes.

Both import paths go through `interop::apply`, which is where the rules about writing
live: the plan is built by a pure function before anything is stored, so a body that is
not a GDTF leaves neither an asset nor a row behind; every write carries one gesture, so
an import is one Ctrl-Z; and a write that fails takes the rest back, which is only
honest because of the first rule.

**What real files taught this reader, once it was pointed at the Share.** Everything
below was written strictly first, passed against the three fixtures checked in beside
it, and failed on the first file downloaded from gdtf-share.com.

- **A DMX value is often a bare number.** The spec's grammar is `value/bytes` and three
  of the first five files pulled off the Share write `1` where it says `1/1`. A bare one
  is one byte, and refusing it refused the whole fixture.
- **`"None"` is a value.** The spec uses the literal string where an attribute has
  nothing to say — `Highlight="None"` on a channel with no highlight — and a reader
  that only accepted `255/1` there refused the whole fixture.
- **`-2147483648` appears in unsigned fields.** `i32::MIN` as a "not set" sentinel, in
  a `WheelSlotIndex` the spec calls a count. Every number in the object model is now
  read leniently and anything unreadable becomes absent, which is what it meant.
- **`"N/A"` appears where the Share's own API declares a float.** A rating nobody has
  given. Strictly typed, one such row failed the deserialization of *the entire list*,
  so the console answered "the GDTF Share answered something this console could not
  read" for every search. The list is now read row by row and an unreadable row costs
  that row.
- **A Share login is a user name, not an email**, and the field was `type="email"`,
  which a browser refuses.
- **Nobody types a fixture's name the way its uploader spaced it.** "mega pointe" found
  nothing, because the Share calls it "Robin MegaPointe". The search matches word by
  word and ignores spacing and hyphens on both sides.
- **Seven files answer to "megapointe" and one of them is Robe's.** The Share says which
  — `uploader` is `"Manuf."` on exactly one — and that beats any ranking this console
  could invent. An earlier attempt ranked by *where* the words matched and got "robe
  mega pointe" backwards, putting a third party's copy above the manufacturer's,
  because the copy had the word "Robe" in its own name.
- **The outermost geometry's model is the base plate, not the fixture.** Reading it for
  `dimensions_m` gave a Robin MegaPointe a height of 9.5 cm. It is the envelope across
  every part at the place its own geometry puts it: 0.40 × 0.45 × 0.25 m, against 22 kg
  and a 39-channel mode, which is a fixture somebody could put on a rider.

Two traps worth recording. **`ParameterBinding::Dmx { channel: u8 }` capped a mode at
255 channels** — gone with modes, offsets are `u16`. And **grouping the frame by channel
instead of by parameter costs what color costs**: a flat list of placed channels
evaluates an RGBW head's color four times a frame, and mixing the whole fixture to pick
one level out of the answer allocates a vector of names per channel per frame. Both
showed up as the frame cost roughly doubling in a debug build and were fixed before
they reached a release one. Measured at 505 fixtures, `--release`: 0.93 ms a frame
against 0.90 ms before, and 0.72 ms evaluating against 0.74 ms — unchanged, which is
what the fix was for.

The lesson under all of those is one the corpus job exists for and could not deliver on
its own: **this reader is only as good as the files it has been pointed at.** Three
hand-written fixtures proved the arithmetic and proved nothing about the shapes real
files take. `scripts/fetch-interop-corpus.sh` with a real Share login is what found
every item above.

The corpus it fetches is five files and each is there for a corner: an RGBWAUV par with
six emitters, the MegaPointe, an Astera PixelBar with a hundred and sixty-five modes and
its cells behind geometry references, a MAC Aura XIP, and a Sunstrip. All five parse,
rewrite stably, agree with the `gdtf` crate about every mode and offset, and import —
the Astera with two warnings out of its 165 modes, which is the "kept at its own
offsets" fallback saying so rather than dropping a channel.

The script itself was wrong in the same way the reader was, and worth recording because
it is the more embarrassing half: it fetched two XSDs and an MVR sample from URLs that
do not exist, reported the 404s, and carried on — a corpus job that looks like it ran.
That repository publishes the spec as Markdown, has no XSD and no samples, and there is
no public collection of MVR files to point at, so MVR material now comes from
`PULT_MVR_SAMPLES` and the script says plainly when it has none. Its Share rids were
invented too; they are real ones now, verified, with a note saying what each is for.

`.github/workflows/ci.yml` is new, because there was none: the default suite, the
frontend, and an `interop-corpus` job that runs `scripts/fetch-interop-corpus.sh` and
the `#[ignore]`d tests over other people's files. The corpus is gitignored; what is
checked in is `testdata/gdtf/`, three small fixtures written here — a dimmer, an RGBW
mover with two modes and two breaks and a 16-bit pan whose fine byte is six slots away
from its coarse one, and a four-cell bar that describes one cell and references it four
times, which is the whole reason a mode's channel list is not its footprint.

```
cargo test -p pult-gdtf                              # the format library
scripts/fetch-interop-corpus.sh                      # other people's files
cargo test -p pult-gdtf -- --ignored                 # against them
curl -X POST http://localhost:7700/api/import/gdtf \
     -H 'content-type: application/vnd.gdtf+zip' --data-binary @head.gdtf
```

### 46. Three flaky roster tests, and none of them was flakiness (done)

`cargo test` failed on `tests/roster.rs` about half the time, and always on a
different test, which is the shape that gets a suite labeled flaky and re-run rather
than read. Three separate causes, none of them timing noise.

**A fetch can take forty-two seconds and the test waited twenty.** A station that
cannot reach a peer asks four times with a ten-second HTTP timeout each, plus backoff.
`eventually` waited a flat twenty seconds. Whether a test passed depended on whether a
dead address refused the connection quickly or hung — which is a property of the
machine, not of the console. The budget is now named where it is spent —
`assets::PEER_ANSWERS_WITHIN` and `plugins::GIVING_UP_TAKES_AT_MOST` — and the test
waits on *that* plus a margin, so changing either constant cannot bring it back.

**One test waited on the wrong thing.** `a_station_arriving_re_drives_a_fetch_that_gave_up`
waited for the failure reason to stop saying "no station" and then asserted the bundle
was on the disk. A reason that has cleared is a fetch that has *started*. It waits for
the fetch to finish now.

**And the connect helper gave up in five and a half seconds.** Ten attempts with a
rising backoff, which is plenty on an idle machine; with every core pinned, twenty-one
tests' worth of stations starting at once all failed there together, and the suite read
as the console being broken rather than the box being loaded. A thirty-second wall-clock
budget replaces the attempt count.

Verified by running the suite eight times with every core pinned, which used to fail
about half the time and now does not fail at all. Worth writing down because the first
two were real facts about the console that only the tests knew: how long a station can
sit in *Fetching* before it says what happened is a number an operator watches, and it
was written in one place and waited on in another.

### 47. MVR: a rig somebody drew (done)

GDTF is a fixture. MVR is the *rig*: where every light hangs, what it hangs off, what
truss that is, what the truss is made of, and which layer of the drawing it belongs to.
This reads one, writes one, and grew the schema by what a real drawing turns out to
contain.

**`crates/pult-mvr` is a format library and knows nothing about this console**, like
`pult-gdtf` beside it — and it depends on that one, for the fixture definitions inside
an archive and for the millimeter Z-up to meter Y-up conversion the two formats share.
A second copy of that conversion is the one bug that would show up as the screen
disagreeing with the lamps.

**A place in the rig is a transform, and the scale is signed.** `Fixture::position` was
a point, or a point and a direction. That is enough to draw a beam and not enough to
draw a rig: a truss is somewhere, it is turned to face somewhere, things hang off it,
and moving it should move them. So a position is now a `Transform` — meters, XYZ Euler
degrees, and a scale — *relative to whatever the fixture hangs off*.

The scale is signed because twenty-one of the forty-three trusses in the first real
file this was pointed at have a basis whose determinant is −1: the drawing mirrored
them. No rotation is a reflection, so an unsigned decomposition brings a mirrored truss
back as some rotation that puts it nearly right, with its bolt holes on the wrong side
and nothing in the numbers admitting it. The reflection is pulled onto X.

**Five new collections**, all keyed by the uuid the file uses: `scene_objects` (with
`Group` for the handle that moves a truss and its lights together), `layers`, `symbols`
— because ninety-five objects in one drawing share ninety-five symbol definitions and
the meshes are the bulk of the archive — `classes`, and `named_assets`, which exists
because a `.3ds` asks for `tx603.jpg` by that string and a content-addressed store has
no names in it.

**Composing a parent chain is worked out twice**, `types/scene.rs` and
`frontend/src/lib/scene.ts`, for the reason `SelectionQuery` is evaluated twice:
dragging a truss re-composes every child per frame and cannot be a round trip.
`testdata/transforms.json` holds them together. Its `matrices` half starts from a
matrix as a file writes one and is read by `pult-backend`, which is where `pult-mvr`
and `pult-schema` meet without either depending on the other.

Consequence: **a geometric selection term reads a world position**, so `evaluate` takes
the scene objects as well as the fixtures. The selection corpus proves it without being
told to — a fixture whose own row puts it at the origin sorts after the one at x=3,
because the truss it hangs off is at x=8.

**Every uuid the file uses is the id the row gets.** An imported fixture's `id` *is* its
MVR uuid, so a re-import updates the drawing rather than doubling it, with no lookup
table to keep, and an export writes the ids back without inventing any. A fixture
*type* is the exception, keyed by the GDTF's own `FixtureTypeID`, because a drawing can
name one definition twice.

The file wins on a re-import — transform, address, mode, name, layer, parent — and what
an earlier import left in a layer this one no longer mentions is **listed under
`missing` and never deleted**: somebody may have taken that light out on purpose. A
fixture whose GDTF the archive does not carry gets a placeholder type rather than being
dropped, so the address, the mode and the place survive until somebody supplies the
real file.

**And the round trip is the test.** Every real file in the corpus, imported, written
back out and read again, gives the same fixtures at the same addresses in the same
modes: 36, 46 and 46 of them.

**Before any of it, showfiles stopped being a migration target.** `upgrades.rs`, both
hand-written legacy `Deserialize` shims and `ParameterBinding::Dmx` are gone. While the
console is in development nobody is carrying a season's work in one, and a migration is
a promise about every shape the data has ever had. What replaces it is a refusal that
says what is wrong, and it needs two checks because a showfile fails two ways. A stamp
— `PRAGMA user_version` against `SCHEMA_GENERATION` — catches a changed *shape*, which
nothing else can see: an `Option` column that fails to parse becomes `None` with no
error. And a scan for a required column nothing filled in catches the additive pass's
own hole, where a new non-`Option` field's column is NULL on every row and
`from_columns` panics mid-open. `add_missing_columns` stays: adding a field is free.

The hand editor's per-parameter channel is derived now rather than typed. Where a
parameter sits belongs to a mode, and a type made by hand has the implicit one, which
lays its parameters out in the order they are listed.

**What real files taught this reader.** Everything below was written strictly first and
failed on a file somebody actually exported.

- **The first file is not well-formed XML.** A grandMA export ends with a NUL byte
  after `</GeneralSceneDescription>`, and every strict parser refuses the whole document
  over one byte nothing reads.
- **A `GDTFSpec` is spelled three ways.** grandMA writes `Vendor@Product` bare;
  Vectorworks writes it with `.gdtf`; and a zip's central directory does not always
  decode a name the way the XML spells it — an ARRI Orbiter with a degree sign in its
  name comes out of the archive as `15┬░` and out of the XML as `15°`. The lookup walks
  down from exact to letters-and-digits-only and says which rung answered. It does
  **not** warn about the extension rung: that is how one whole family of exporters
  spells a spec, and a line per fixture is a report nobody reads.
- **`Color="nan,nan,nan"` is in a real Robe file**, on a color wheel's black slot, and
  Rust parses "nan" into a number quite happily. What followed was worse than a refusal:
  the NaN reached the schema, `serde_json` wrote it as `null`, and the fixture type was
  stored as a row that could never be read back. Silent loss, with no bad data to blame.
  Reachable through `/api/import/gdtf` too, so it was a latent defect in task 45's path
  as much as in this one.
- **Every `Option<u32>` in the schema was losing its value.** `#[derive(PultSchema)]`
  stores an optional field as JSON text but gave the column the *inner* type's affinity,
  so `Option<u32>` declared INTEGER, SQLite converted the text `101` to the number 101
  on the way in, the text-based reader found no text on the way out, and the field read
  back as `None`. `Fixture::fixture_number` was the first optional number the schema had
  ever had, which is why nothing caught it before.
- **`order` is a SQL keyword** and the generated `CREATE TABLE` does not quote one. A
  `Layer::order` column fails to open the show; it is `sort_order`.
- **Two fixture types can honestly want the same file name.** One drawing carries the
  same Robe head twice — two `FixtureTypeID`s, one product name — and written under one
  archive entry they become one type on the way back in, with half the rig repatching
  itself. A name already taken gets a number, in id order, so two exports of one show
  write the same names. Worth recording that the guess going in was wrong: those two
  files were assumed to be the same file under two names, and they are not. Same byte
  count, different sha256, different `FixtureTypeID` — genuinely two definitions, and no
  keying strategy collapses them.

- **And `scripts/demo.sh` was broken for two commits without a test noticing.** The
  seed still wrote a `ParameterBinding::Dmx`, which the schema no longer has, so the
  demo came up empty — and nothing in `cargo test` runs the seed. It was found by
  running `--measure`, which is the only thing in the repository that does. Worth
  knowing: the seed is a client of the write path like any other, and the suite does
  not exercise it.

**Two more that only the second implementation could find**, both in the pair that
turns an aim into a rotation and back. `atan2(-0, -0)` is −π, so a light hung straight
down — which has no bearing to speak of — was stored as turned all the way round, and
the epsilons that came back out of the angles then read as a bearing of 45°: every beam
in the demo pointed the wrong way. And `facing` returned `-0` components, which flips
any bearing taken off one. Neither is visible from one side; writing the browser's half
against the same corpus is what surfaced them.

**The browser draws it.** `geometry.ts` loads a mesh once per sha and clones it per
object. A `.3ds` is Z-up and is turned in that one place; its textures resolve through
`named_assets` and three.js's own URL modifier, so nothing below that line knows assets
are addressed by hash; and a file the loader refuses becomes a placeholder box, because
a rig view that goes blank over one bad mesh in two hundred is worse than one with a
box in it. A mirrored instance gets its own material — negative scale reverses winding.
The Layers panel shows and hides parts of the drawing, per browser, and hiding one takes
its objects out of the plan and the rig **and nowhere else**: a hidden fixture still
takes a cue, still answers a group, and is still in the patch.

And the beam maths now reads a *world* position: a light on a truss somebody turned
points where the truss points it.

**Measured, and the honest reading is "unchanged".** At 505 fixtures, `--release`:
0.24 ms a frame and 0.19 ms evaluating on one run, 0.36 ms and 0.29 ms on the next.
Task 45's baseline was 0.93 ms and 0.72 ms. Both of these are well under it, and the
right conclusion is *not* that this task made anything four times faster — nothing in
it touches the render path. The spread between two consecutive runs on an idle machine
is 50%, which is larger than any change this work could have caused, so the number that
matters is that nothing leaked into the frame. Worth remembering the next time a figure
here is quoted as a comparison: one run of `--measure` is not a benchmark.

The browser has its own figure now, in the rig view's toolbar, and it is a different
number for a different thing: **8.3 ms a frame** with both corpus rigs loaded — 138
fixtures, 150 objects and about a hundred meshes. That is read by hand, because
`--measure` starts no browser on purpose.

Checked against the corpus through the actual UI, which is the thing the tests cannot
say. A grandMA export of a Moulin Rouge show imports as 102 rows, its fixtures in the
patch under the mode names the file uses — `63: DIM RGBAWS DIM RGBAWS`, universe 1,
channels 37 to 148. A Vectorworks drawing of a festival stage imports as 352 more and
draws as a rig: trusses with their lattice, the towers holding them up, the deck, and
the fixtures hanging off them in rows.

```
scripts/fetch-interop-corpus.sh                             # with PULT_MVR_SAMPLES set
cargo test -p pult-mvr -- --ignored                         # the format library
cargo test -p pult-backend --test mvr_corpus -- --ignored   # and what it becomes here
curl -X POST http://localhost:7700/api/import/mvr \
     -H 'content-type: application/vnd.mvr-scene+zip' --data-binary @rig.mvr
curl -o rig.mvr http://localhost:7700/api/export/mvr
```

What it does **not** do is edit. Nothing can be moved, rotated, parented or placed in
either view yet, fixture bodies are still markers, and gobo images are still not
extracted. Those are `scene-editing` and `gdtf-share-panel-polish`, both of which this
task's asset pipeline is what was blocking.

### 48. The console shows its own log (done)

`tracing` wrote to stdout and nothing captured it, so **on every way of running this
that is not a terminal, the log did not exist**: `pult-gui` wrote to a stdout nobody
was looking at, a packaged `.app` had nowhere to write it at all, and a browser on the
network — which is a whole console by design — had no access to any machine's stdout.
Plugins were logging into that void too. `wit/pult-plugin.wit`'s `logging.log` promises
an author that their message "lands in the station's log", and it did, and the log was
nowhere. That was the argument for doing this first: it is the audience with no
workaround.

**A line is a function of what is driving it, and the log is the exception.** Almost
everything else in this console is evaluated on demand; a log is an append-only stream
of things that already happened. So the shape had to be found rather than inherited,
and the one open question at the top of the entry — where the lines live — had a wrong
answer that looked obvious. A LOCAL ring in `ShowState` beside `output_status` would
have been uniform with every other LOCAL path, and it would have **rewritten and
rebroadcast the entire buffer as JSON on every line**.

What it turned out not to need was a new protocol shape either. `UpdateBroadcast`
(`engine/mod.rs`) is a plain `broadcast::Sender<(Path, Value)>` in `AppState`, and
`ws_registry.broadcast_update` matches *any* path against a session's subscription
patterns — neither requires the path to exist in `ShowState`. So appends ride the
existing `Update` message on the `logs` path, gathered for `COALESCE_MS` so a burst of
two hundred lines is two messages, and pushed **without going through the engine
actor** — which is the property that matters, because queueing diagnostics behind
whatever the console is busy with is exactly wrong at the moment somebody is reading
them. The backlog comes from a `log.tail` station RPC. A browser with the panel closed
subscribes to nothing and costs nothing, so task 44's "no updates to a browser during a
fade" is still true.

**The subscriber cannot be built inside the station.** `tracing_subscriber::init` is
once per *process* and a station is a library a process may start more than one of —
`tests/stores.rs` and `tests/plugins.rs` each run three. So `logging::install` builds
the whole subscriber, `fmt` layer and `EnvFilter` unchanged, with the capture layer
beside them, and hands back a `LogHandle` that both binaries put in `Config` as a
`#[serde(skip)]` field. A station given none simply has no log, which is what every
existing test wanted and why none of them changed. `logging::detached` is the same
thing with nothing feeding it, for a process that already has a subscriber.

That split found a real bug on the way. `start` was reading preferences and setting the
levels from them **per station**, which silently overwrote whatever the caller had
asked for. Preferences are one file per machine and `install` is the one call per
process; that is where the two line up, and `detached` gets exactly the levels it was
given.

**Two levels, not one, and the second was the user's idea rather than the entry's.**
`log_level` is what this station keeps — the ring, the panel, the file. `peer_log_level`
is what it puts on the sync link, `warn` by default. So a peer's warnings and errors
always arrive without anyone asking, and nobody's `debug` crosses the network that is
also carrying the show. A booth watching the roof station can ask for more
(`SyncMessage::LogRaise`, protocol 5), and:

**A raise is clamped to what the peer itself captures.** If the roof is keeping `info`,
its `debug` events are dropped by its own layer before anything could forward them, so
no ask can produce them. Reaching *past* that would mean one console changing what
another keeps in its ring and writes to its file, which is not a thing a log panel
should be able to do. `publish_level_for` is the whole rule and is in one place,
because it fails silently in both directions: too low and an escalation shows nothing,
too high and a station publishes what it never kept.

**And nothing expires.** The first draft of this called the raise "per-connection state
that must unwind correctly" and assumed a TTL and a renewal timer. Reading the code
said otherwise: `ws_registry.remove_session` already fires when a browser goes, so the
ask is recomputed from who is actually watching and the peer is told the new answer —
including "nobody". A booth that dies takes its TCP connection with it, and the sync
layer's dead-link timeout reaps that. There is nothing to expire because nothing
outlives its connection, and the timer that was nearly built would have been a second
mechanism for a problem the first one already solved.

**A source is a field, not a prefix.** `host_impls.rs` used to interpolate
`[plugin:<id>]` into the message text. It now records `plugin = %id` as a `tracing`
field, which `LogSource` lifts into `Station | Plugin(id) | Browser(session)`, so the
panel's per-plugin filter reads a field rather than parsing text — a message that
merely contains a bracket cannot defeat it, and there is a test that says so. `fmt`
still prints it, as `plugin=<id>` at the end of the line, so a terminal and
`.demo/backend.log` lose nothing but the position.

**The browser reports itself.** `window.onerror` and `unhandledrejection` go through a
`log.report` RPC, deduped and rate-limited so a panel throwing every frame is one line
and a count rather than five thousand lines that push out everything explaining why.
They cross to peers like any other line, because the tablet at the back of the room is
the console nobody is watching. That also gave system-stats-panel the precedent it
needed: a browser reporting on itself to the station now has a working path, and
task 49 used exactly it.

**Ordering is honest rather than exact.** Each line carries the emitting station's own
`seq` and clock. `(node_id, seq)` is what lets the browser merge the `log.tail` backlog
with the live stream — they overlap by construction — and it is what makes a dropped
line *visible*: the panel says "1,204 lines from roof-2 did not arrive" instead of
quietly skipping them. Across stations the merge is by `at_ms`, which is only as close
as their skew allows, and finding that out is what opened the `station-clock-offset`
entry below.

Two traps worth keeping.

**Two runs of the integration test are not one.** Three of the five failed under
`cargo test` and passed in isolation, and the failures were fixed sleeps: the raise is
asynchronous, so a test that says "raise, sleep 200 ms, assert" is asserting on how
fast the machine is. They poll now. The negative assertion needed the same treatment
in reverse and one thing more — after a withdrawal the withdrawal is *in flight*, and
lines said in that window should still arrive, so the test asserts "goes quiet and
stays quiet for three rounds" rather than "is quiet at once".

**A tail's limit applies after the level, not before it.** Asking for the last two
`warn` lines out of a ring holding six `debug` ones has to walk back past them, or the
panel shows nothing and looks broken. There is a test for that, because the natural
implementation gets it wrong.

```
cargo test -p pult-backend --lib logging      # the ring, the levels, the file
cargo test -p pult-backend --test logs        # two stations over a real sync link
cd frontend && npm test                       # merge, gaps, and the report throttle
```

### 49. What the console costs, what the machine costs, and what is on the wire (done)

Task 44 gave a station the ability to say what its own output frames cost and put the
figures on the `stations` row, where **nothing in the frontend read them**. And the
number that was missing entirely was the browser's: since the engine lost its tick a
console *is* a page evaluating a rig in wasm on every animation frame against a clock
it had to estimate, and no instrument anywhere could see one. The machine struggling in
a room where every station is comfortable is the tablet at the back of it.

**The panel split into two panels rather than growing.** The Stations panel was already
a table of nine columns mixing two questions — who is in the session, and what each
machine costs — and the browsers had to go somewhere. So `stations` keeps the network:
hostname, leader, sync address, outputs, fixture share, heard-ago. The new `system`
panel takes what each machine costs — the console's own processor and memory, the
machine's around it, what is on the wire, and a line per output connector — and puts
the browsers underneath them. **Latency is deliberately in both**, because it is the one figure that
answers both questions. The Setup preset became a 2×2 grid to hold the extra tile:
outputs beside system, stations beside show and session.

**A browser is not a station and must not appear in `stations`.** That collection is one
row per node, written by the node about itself and replicated; a tab that closes has to
leave nothing behind. So `clients` is a new LOCAL path, a map keyed by the *short*
session id — the same eight characters `LogSource::Browser` already carries, so a
warning in the System Log and a row in the System panel are recognizably the same tab.

**The open question the entry carried was whether a browser's figures replicate, and
the answer is no — but the exception does.** Task 48 answered the neighboring question
for a *log line* with "yes, at a quieter threshold". A fault is occasional and a frame
rate is every second, and that difference is the whole of it: a row per browser per
report crossing the sync link for ever is a stream nobody reads, on the same network as
the Art-Net. So the continuous figures stay with the station serving the page, the way
`peers` does, and what crosses is the *exception* — a window under 20 fps, or one frame
over 100 ms, becomes a `warn` through the `log.report` path that already reaches every
console. The useful property survives at the moment it is useful.

**Measured in the loop that already exists.** `stores/output.ts` evaluates the rig once
per animation frame, so the frame time and the evaluating half are taken there rather
than in a loop of this task's own — a second `requestAnimationFrame` loop would keep a
page rendering purely to prove that it can, which is exactly the wrong thing to do to
the tablet being diagnosed. The consequence is that **a page drawing nothing measures
nothing**, and says so: `frames` is `None`, and the panel prints "drawing nothing"
rather than a frame rate of zero, for the same reason an idle connector carries no
`FrameCost` at all.

The frame figure is the **gap between frames**, not the work done inside one. A page
whose own work takes 2 ms and which is nonetheless served a frame every 200 ms is a
page that is stuttering, and only the gap says so.

**The clock offset is read, not re-measured.** `ws/clock.ts` already maintains an
estimate the page is evaluating against, and this reports that one. A second estimate of
the same quantity would be a second answer to it, and the panel is meant to show what
the page is actually using — which is also the figure that says whether anything else it
shows can be trusted, since a page that has placed itself wrongly draws every fade out
by exactly that much, plausibly.

**And a figure gets a line, kept by whoever is looking at it.** Every report is one
*closed window* and nothing on the wire carries a series — a growing series on a
replicated row being the one thing this entry said a row cannot hold. So the history is
the reader's: `frontend/src/lib/trace.ts` keeps the last sixty readings the tile
actually witnessed, two minutes at the report interval, and draws a sparkline beside
each connector's mean frame and each browser's frame rate. A line therefore starts empty
when the tile is opened and covers only what that tile saw, which the panel says out
loud rather than implying a record it does not have.

Two rules in there that the obvious implementation gets wrong. A trace deduplicates by
the *window's stamp* rather than by value, because a station that has gone quiet is
still being rendered with its last figure — taking every render as a reading would draw
a flat line, which reads as a machine steadily working rather than one that has stopped
talking. And a sparkline is scaled **from zero**, not from its own lowest point: these
are costs and rates, and a frame time bouncing between 4.0 and 4.1 ms has to read as
flat rather than as an alarming sawtooth. A browser's line is drawn against 60 fps
rather than against its own best, which is what makes two browsers' lines comparable.

Three things that had to be decided rather than assumed.

**A page cannot name its own key.** The station fills in `session` and stamps `at_ms`
rather than believing what arrived: a browser's clock is the thing in question here, and
a tab that could name its own key could write over another tab's row. There is a test
that says so. Which leaves the page not knowing which row is itself — so `client.report`
**answers the key it landed under**, and that is the only way a browser learns its own
session id.

**A row is a reading, so it is dropped when it stops being one.** Unlike task 48's log
raise — which could be left to expire with its connection, because it is an *ask* — a
client row is the last thing a page said, and a socket can stay open long after the page
stopped saying anything. So a disconnect is the usual end of a row and a sweep is the
other, at **ninety seconds** rather than sixty: a browser throttles a backgrounded tab's
timers to roughly one a minute, and pruning at the throttle would make the tablet at the
back of the room flicker out of the list and back on alternate sweeps.

**Reporting is not something a panel opts into.** Every page reports every two seconds
whether or not anybody has the System panel open anywhere, because the browser worth
knowing about is precisely the one with nobody in front of it. One WebSocket message per
browser per two seconds, matching `REPORT_INTERVAL` so a station row and a client row
are the same age.

**And what is on the wire, which is four figures and not one.** The entry listed
network throughput among what was missing, and the word turns out to name four
different things measured in four different places — so the panel shows them apart
rather than adding them up:

- **What each connector put out**, counted in `Frame` at the point the packet is
  handed to the socket. *After* the dedup, which is the whole value of it: the DMX
  family skips a universe whose image has not changed and is not yet due a refresh,
  so a settled rig sends a fraction of what its universe count suggests, and a figure
  derived from the patch would hide exactly the optimization it is there to show.
- **What crossed each peer link**, counted around the socket rather than at the twelve
  places that write a frame. `protocol::Counted` wraps the `TcpStream` before it is
  split, so the handshake, the catch-up batches, the heartbeats and a raised log are
  all in the figure and none of them had to remember to say so. `S: Unpin` rather than
  a pin projection, which is what let it be forty lines and no new dependency.
- **What the station sent each browser**, counted in the socket's own send task. This
  is the one figure a page cannot supply — no browser API says how many bytes arrived
  on a WebSocket — so it sits beside `session` and `at_ms` as something the station
  fills in, over the window between two of that page's reports.
- **What the machine's interfaces carried**, which is not the console at all.

**And the machine itself, which is the other half of every figure on the row.**
`cpu_percent` and `mem_used` are *this process* and deliberately so — a console sharing
a box with something else should report what it is costing, not what the box is. The
sentence that finishes is `MachineStats`: global CPU across every core, memory and swap
in use, the load average, how long the machine has been up as against how long this
backend has, free space on **the volume the showfile is written to**, and the warmest
sensor the machine exposes. The pair is the point. A station at 4% on a machine at 96%
is not a comfortable station; it is one about to be starved by something nobody is
looking at, and until now no console could say so about itself.

**A process percentage and a machine percentage are not the same unit**, and putting
them side by side is how you find that out. `sysinfo` reports a process's CPU as a
share of *one core* — a multi-threaded console can exceed 100% — and the machine's as a
share of all of them, so an unlabeled 15.2% beside an unlabeled 6.4% reads as the
console using more than the box it is in. The panel says "of a core" and "of 18 cores"
and spells the comparison out in words: *this console is 0.8% of it*. The whole value
of publishing the pair is that comparison, so an axis it is silently wrong on would
have been worse than not publishing it.

Three of those were chosen for what ends a show rather than what slows one. A full
disk is a show that cannot be saved. Swap in use on a console is a fade that will
stutter. And a temperature is the honest answer for a station in a truss-mounted case
in a roof void, which is a thermal question long before it is a processing one — the
warmest sensor rather than one named, because what a machine calls its packages differs
per platform and per vendor while the question does not.

That is where `systemstat` was looked at and not taken: `sysinfo` is already a
dependency, already refreshed by this reporter every window, and has all of it behind
`network`, `disk` and `component` features that were simply switched off. A second
crate for figures the first one already had would have been a second thing to keep
working on four release targets.

**A relative showfile path resolves to no volume at all.** A mount point is absolute,
so `starts_with` matches none of them and the disk figure comes out as a plausible
zero — and a relative showfile is the ordinary case rather than a corner one, since
`demo.sh` passes `.demo/demo.db` and a console started from its own directory passes a
bare name. The path is absolutised once, in the reporter's constructor, by resolving
the *directory* and putting the file name back: canonicalizing the file itself fails
when the show is about to be created, which is exactly when a console is started. The
test that caught it is the one that asserts the machine answers at all, which is the
argument for asserting that rather than trusting a platform layer to be non-empty.

Two traps in it. **Loopback has to come out**, or a laptop running `demo.sh` counts
every byte it sends itself twice, once each way, and swamps the figure. And
**`PeerLatency` must not replace the link row whole** — it fires per heartbeat, more
often than the byte window closes, so the obvious `insert` wipes the counters and
throughput reads zero almost always. The two halves of a `PeerLink` are measured on
different schedules and each writes only its own.

One hole, named rather than hidden: the per-port commands an OpenHaunt node is given
travel over MQTT from the device manager, on its own schedule and inside nobody's
frame, so they are not in the output figure. Small by construction — a three-second
fade is one message to a node that can run it, not a hundred and twenty — and the
panel says so.

**And the figure found a bug on its first evening, which is the argument for having
it.** An sACN output configured for universe 1 alone reported 55 kB/s at 35 frames a
second, which is about two and a half universes' worth of packet per frame and not
one. `OutputConfig::universes` documents itself as "which universes to send" and
`carries()` is the predicate for it — and **only `OutputCoverage::of` ever calls it**.
The connectors render every universe in the patch and send every one that the dedup
has not settled, so an output restricted to one universe is transmitting all seven,
and the Outputs panel's coverage warnings describe a routing nobody implements. Left
unfixed here deliberately: this task is an instrument, and changing which universes
reach a wire is a change to what reaches lamps. It wants its own entry and its own
decision — whether `carries` should gate the send, or whether the field should stop
claiming to.

```
cargo test -p pult-backend --lib clients   # the map, the sweep, and who may write a row
cargo test -p pult-schema client           # a frame rate read off its window
cd frontend && npm test                    # the meter, the traces, and what counts as struggling
```

What is left of the entry's list is **sync backlog** and **broker stats**. Network
throughput is done and then some — four figures rather than the one the entry imagined
— and WebSocket client counts are the Browsers section, which counts them by listing
them. The two remaining are a figure each and neither was blocking anything: a backlog
is a depth on the sync channel and belongs with `station-clock-offset`, which is
already reading that link; broker stats belong to the OpenHaunt device manager, which
is also where the MQTT bytes this task could not count honestly would come from. Both
are better done there than bolted on here. What was blocking `performance-tests` was
the browser figure, and that exists now.

### 50. What actually leaves the console (done)

The third of the three panels task 48 opened, and the one that had to answer nothing
new: *Stations* is who is here, *System* is what it costs, and **On the wire** is
which bytes went. A DMX sheet per universe, and the messages a node was sent.

**Asked for, never published — and the entry already knew why.** A universe image is
512 bytes forty times a second. Task 49 settled the same question for browser stats:
continuous figures stay where they are and only the exception crosses. So a view of a
connector's traffic exists **while somebody is watching and not otherwise**.
`infra/connectors/viewers.rs` holds who is looking, `output.watch` and
`output.unwatch` are the RPCs, and a connector nobody is watching is never asked —
the manager's view arm sleeps for an hour rather than waking ten times a second to
find out that nobody is there. Nothing expires: the ask is recomputed from who is
here, so a tab that vanishes stops the drawing as surely as one that closes.

That left one question the entry raised and did not answer: snapshot on demand, or
diff at panel rate. **Both, in the simplest form each can take.** The rate is 100 ms,
because ten a second reads as live and forty does not read at all; and a drawn view
that has not changed is not sent, so a settled rig with the panel open costs nothing.
The comparison excludes the stamp, or every redraw would be news.

**The pluggable half.** A connector describes its
own traffic in **shapes rather than protocols**: `OutputPlugin::observe(focus)` answers
`Vec<OutputSection>`, each carrying a `SectionBody` — `Universes` or `Messages` today
— and `frontend/src/lib/components/wire/views.ts` is the one place a shape becomes a
component. So an output whose traffic carries universes gets the DMX sheet for
nothing; one that looks like neither adds a variant, a component and one line in that
table, and no panel changes. A shape this build has never heard of draws as itself
rather than vanishing, which is the rule the layout tree already follows for a panel
id it does not know and the geometry loader for a mesh it cannot read. And `observe`
defaults to `None`, so a connector that does not describe itself says so and the
panel prints that rather than an empty sheet.

`focus` is opaque the whole way through — it is named in the connector's own terms, a
universe number or a node's serial — because a field per protocol is exactly what a
seam meant to carry a protocol nobody has written yet cannot have. The one place a
universe is spelled as a focus string is `universeFocus`, beside the sheet that asks
for one.

**A peer's output is asked for down the link**, because only the station holding a
socket can say what went through it. `SyncMessage::OutputWatch` carries the whole ask
and empty is the withdrawal; `OutputTraffic` carries the answer back. Protocol version
6, and the same shape `LogRaise`/`LogLines` already had. A peer's ask lands in the
*same* `Viewers` table a browser's does, with the peer standing in for a session — so
a connector cannot tell a booth across the room from a tab on this machine, and there
is one unwind rather than two.

Three things worth holding on to.

**The DMX family pays nothing for being watched.** `UniverseCache::observe` reads the
images the dedup was already keeping, because skipping an unchanged universe needs
them anyway. Art-Net, sACN and the sACN a gateway is fed all answer through it, so a
sheet reads the same whichever carried the universe — and watching costs nothing on
the frame path, which is what makes it safe to offer on a rig that is already busy.

**A keep-alive is not movement.** The cache now records when a universe last *changed*
as well as when it was last *sent*, because the two differ by design: a settled
universe goes out every 800 ms and has not changed in an hour. A sheet that read the
send as movement would report every idle universe as busy, which is the failure mode
of every DMX tester that only has one timestamp.

**What is not free is a ring.** Discrete messages have to be kept to be shown, so
`OutputPlugin::watched` tells a connector whether anybody is reading at all. OpenHaunt
keeps its port commands only while somebody is, and throws away what it held when the
last viewer goes — it was a picture of what happened while somebody was looking, and
nobody was. Two rings then, the connector's and `frontend/src/lib/wire.ts`'s, and
**both count what they dropped**: the station's drains on every look, the browser's is
bounded by what a person can read, and neither loses a message silently, for the
reason the system log makes a gap in `seq` visible.

One thing this panel makes visible rather than fixes. Task 49 found that
`OutputConfig::universes` claims to be a filter and only `OutputCoverage::of` ever
calls `carries()` — the connectors render every universe in the patch and send every
one the dedup has not settled. **The sheet's universe chips are now where an operator
sees that**: an output restricted to universe 1 lists every universe in the show. Left
unfixed here for the reason task 49 left it: changing which universes reach a wire is a
change to what reaches lamps, and it wants its own decision. It has an entry now.

```
cargo test -p pult-backend --lib connectors   # the registry, the cache, and who is drawn for
cargo test -p pult-backend --test wire        # two stations, and a console watching the other's wire
cd frontend && npm test                       # what a browser makes of the batches
```

### 51. What it actually costs at five thousand, and a beam that reads as light (done)

Three items at once — performance-tests, rig-viewer-fidelity and engine-admission —
because the last two are answers to the first, and doing them apart is how each gets
decided on taste instead of on a number. One task rather than three, on the same
reasoning: they were one piece of work and the decisions cross between them.

**The instrument was wrong first, and that was the whole blocker.** `demo-measure.mjs`
slept a second, slept four more, read `stations` once and printed whatever window
happened to be sitting in the row. One sample of one two-second window, caught at an
arbitrary phase against the station's own reporting tick — and the window it printed
could still be half full of the cue-taking the script does to get the show moving.
Two runs at 505 fixtures came out fifty per cent apart, and that is why.

The fix is three things. Take several windows and report the **median with the spread
beside it**. Discard the first. And, before any of that, **wait for the cue-taking to
go quiet** rather than sleeping a guessed constant — quiet is the real end of the
burst on any rig size, where a constant is right only for the one it was measured on.
That last one mattered most: it took the frame spread from 92% to 8%, the CPU spread
from 2332% to 14%, and two consecutive runs from 50% apart to **3.4%** apart. The
instrument now prints how much it disagrees with itself, and refuses to be compared
when that is over a quarter.

One thing it found on the way, and it is worth writing down because it looked exactly
like a regression. The script reported **300 browser updates during a run**, against
the zero task 44 promised. Nothing was wrong with the console: taking a cue writes
`live_fades` per captured fixture, three hundred of them on a 505-fixture rig, and the
script zeroed its counter the instant the last `goNext` returned while those
broadcasts were still flushing. A second station connected to the same running show
saw zero. The measurement was counting its own setup.

**What five thousand fixtures actually cost.** In release, `--size 5000`:

| | 505 fixtures | 5000 fixtures |
|---|---|---|
| frame | 0.89 ms (±8%) | **4.77 ms** (±8%) |
| evaluating | 0.71 ms (81%) | 4.50 ms (**94%**) |
| assembling | 0.00 ms | 0.00 ms |
| socket | 0.17 ms (19%) | 0.27 ms (6%) |
| rate | 36 Hz | 29 Hz |
| browser updates in 10 s | 0 | 0 |

**The entry's own prediction was wrong in the way that mattered.** It said "per-universe
assembly and 59 socket writes are the part of the frame that does not shrink", and
expected the station to be fine and the browser not to be. Assembly and the socket are
**6% of the frame** at five thousand. The third figure — assembly against the socket
write, added by hand exactly as the entry suggested — is what shows that, and it turned
the whole prediction over. Evaluating is 94%, and it is *sublinear*: ten times the rig
for six and a half times the cost.

So the two questions this was measured for are answered, and neither the way it was
guessed:

- **Rayon over fixtures inside a connector's frame** is the only lever with anything
  under it. Everything else is noise beside 94%. But at 19% of a 25 ms budget it is
  not urgent, which is the more useful half of the answer.
- **Instancing the fixture bodies** does not have to be decided yet, so it is not.
  The viewer went imperative, which buys the option without presuming it.

The one figure that is not comfortable is the **rate**: 29 Hz where DMX wants 40, on a
frame that is using a fifth of its budget. That is not frame cost, and it was written
up as `connector-frame-rate` — the item this measurement most argued for, and task 56.

**Threlte is gone, and the two live defects went with it.** Three files, 844 lines,
and the hard part was already imperative: gizmo picking and dragging were hand-written
raycasting before this. What the declarative layer actually supplied was a canvas, a
render loop, hover events and an HTML overlay. What it also supplied was both defects
this entry carried — `<T.ConeGeometry args={...}>` had reactive `args`, so a geometry
was rebuilt per fixture per frame; and a `<T.SpotLight>` inside `{#if level > 0.01}`
changed the scene's light count as a fade crossed 1%, recompiling every material in
the scene on the most ordinary thing a console does. **Both are gone by construction
rather than by fix**, which is what the entry predicted for the first and not the
second.

`camera-controls` stays as a direct dependency: only the Threlte wrapper went, and
every `controls.setLookAt` survived unchanged.

**The beam is not geometry.** One instanced open-ended cylinder for the whole rig, and
the cone is vertex displacement — the far ring scaled by `tan(angle)` times the throw
in the vertex shader, so a zoom costs one float in a buffer. Brightness is the tube's
own surface normal against the view, raised to a power that falls with how end-on the
beam is seen — so side-on the edges fade to nothing and down the barrel the whole disc
lights up, one term for both — times an attenuation in meters that is steeper for a
wider beam, all additive blending in one fragment shader with no post-processing chain.
Color is scaled in HSV, **value only**, so a dim beam keeps its hue rather than
crushing towards gray. Haze is turbulence in world space with time as the third axis,
floored at the beam's own intensity; value noise rather than simplex, because four
octaves of it is a dozen lines somebody can check.

The first shader landed here got the silhouette wrong and it was visible at once: it
took the term from the beam's *axis* against the eye, which is the same for every pixel
across the beam and so cannot make the edge differ from the middle, and drew flat,
hard-edged, faceted cones. It also wrote the strength into alpha, which additive
blending multiplies the color by, so everything was squared into a ghost; started
every beam from a point rather than the lens; and multiplied by smooth noise, which
took light away in blobs. The fix is the paragraph above, checked against a
standalone page rendering five beams from four camera positions rather than against
the demo, whose one lamp from front of house was too little to judge a shader by.

**Haze is show data**, seeded from a station preference the way `home_fade_ms` is: how
hazy the room is is a fact about the room rather than about the screen looking at it.
It reaches no lamp. Note the cost, which is the `home_fade_ms` cost and deliberate:
SQLite cannot add a NOT NULL column without a default, so `add_missing_columns` adds it
nullable and the required-column check then refuses an older showfile, plainly. No
`SCHEMA_GENERATION` bump — a showfile is not a migration target.

**Strobe cost almost nothing, because the entry was out of date.** `ParameterKind::Shutter`
and `ParameterKind::Strobe` already existed, and `attributes.rs` already mapped
`Shutter1`, `Shutter1Strobe`, `StrobeFrequency` and `StrobeRate` in both directions with
tests. All that was missing was the drawing. And the drawing is the *only* place it
could go: a strobe channel carries a **rate**, the console sends the byte and the
fixture does the flashing, so `pult-render` has nothing to work out and needs no corpus
case. The square wave is in `beam.ts` because it is a fact about the picture.

**The disk is off the actor, and the batch has no constant in it.** `persist`,
`oplog::append` and `order::save` were awaited inside the actor's command arm against a
pool of one connection, so one operator's edit waited behind another's fsync. A queue
where each reply waits for its *own* fsync would serialize them just as thoroughly, so
the writer commits a **group**: while a commit is in flight everything that arrives
queues up, and when it lands they all go into the next one. That is the whole rule —
no window in milliseconds and no batch size, because a constant would have to be right
for somebody else's disk. On a fast disk with one operator it degenerates to one write
per commit and adds no latency.

A command still replies only when its write is durable: the actor hands its receipts to
a task that answers the caller when they land. The non-goal held — no new durability
guarantee, and none taken away.

**Moving the write off the actor's thread was not enough, and the first attempt proved
it.** While the actor still `await`ed each write before reading its next command, the
writer never held more than one submission and had nothing to group, so a
five-thousand-row import was five thousand commits. Coalescing inside the batch did
nothing at all until the actor stopped waiting, which is the useful lesson: the disk
being on another task and the disk being out of the critical path are different things.

**The oplog is the exception and stays awaited.** Entity state is read from memory, so a
create that has not reached the disk is still visible to the next `Get` — which is what
makes deferring it safe. The oplog is read *back from the file*: undo is a query over it,
the History panel reads it, and a peer catching up is served `oplog::since` from SQLite.
Deferring it raced a user's own Ctrl-Z against their own write, and **seven tests said so
immediately**. Worth knowing for showfile-management, which proposed keeping the show in
memory until an explicit save: that proposal has the same problem and a larger version of
it, since undo, history and catch-up all read persisted state today. **Task 52 took the
proposal off the table for exactly this reason** — Save is a checkpoint, the crash
journal keeps writing, and a version is a copy of a file that is always current.

**And the write path had a quadratic in it that none of this was about.** `persist_order`
rewrote the *whole* collection order after every create — a DELETE and N INSERTs, N times,
which is about 12.5 million inserts to patch 5000 fixtures. Seeding that rig took over two
minutes; with `order::append` doing the one row a create actually needs it takes 78
seconds, and 2000 fixtures went from 21.9 s to 6.3 s. The comment on `order::save` said
creates are human-paced, which is true of an operator and false of an MVR import.

**And the larger quadratic was not the disk at all.** With the order writes fixed, seeding
5000 fixtures still took 78 seconds where everything on the persistence path accounted for
three. The cost was `broadcast_after_set`: a create has to broadcast the *collection*,
because a subscriber watching `fixtures` is watching the collection and a pattern matched
against `fixtures/__create` reaches nobody — so every created fixture deep-cloned every
fixture already in the show, as JSON.

Coalescing it is what fixed it, and the first attempt at that is worth recording because it
barely worked. "Flush when the queue is empty" sounds sufficient and is not: a client with
sixty-four writes in flight empties the queue between almost every one of them, so it still
flushed per row and bought a factor of two. A **ceiling in time** is what was wanted —
`COLLECTION_FLUSH_EVERY`, fifty milliseconds — which is twenty a second, faster than anybody
reads a list filling up, and a bound that holds however the queue happens to behave. It is a
ceiling on a burst rather than a delay on a write: an idle console has not flushed for far
longer than that, so a single create still goes out at once.

| | before | after |
|---|---|---|
| 2000 fixtures | 21.9 s | **1.01 s** |
| 5000 fixtures | over 120 s | **3.40 s** |
| 5000 with 300 cues | over 120 s | **6.19 s** |

One trap, and it hangs rather than slows. **An owed broadcast has to be able to wake the
engine loop.** The last write of a burst marks the collection, the flush is not yet due,
and the actor blocks on whatever the show wants next — on a settled station, never. So the
sleep is shortened to what is left of the interval and the wake branch flushes. Two tests
caught it, one of them by never finishing.

Twenty-fold, and linear again. The lesson worth keeping is the order the two were found in:
the disk was the obvious suspect and was real but minor, and the expensive thing was a
broadcast nobody was reading. **Measuring which is which is why the instrument came first.**

Two things it needed. A **second pool** to the same file, because the showfile is WAL
and a peer's catch-up read must not queue behind a commit or land inside one; a show
in memory shares the one pool instead, since every `sqlite::memory:` connection is a
different database. And `order::save` stays **outside** the batch — it opens its own
transaction and SQLite has no nested `BEGIN` — which is free, because an order changes
when something is created or moved and never when a value does.

**Per-source admission is a queue per class, in front of the engine rather than inside
it.** Plugins, browsers and catching-up peers shared one 256-deep channel with no
priority, so the way to make an operator's fader stop responding was for somebody's
plugin to be busy. Now each of Operator, Station, Peer and Plugin has its own bounded
queue and a router forwards in weighted turns. The engine still reads one channel and
still knows nothing about where a command came from, so `EngineCommand` is unchanged
and none of the 44 `.0` call sites had to learn a new shape.

The weights are **turns, not priorities**. Strict priority starves, and a peer replaying
twenty minutes of oplog would never finish while anybody was programming. And a full
queue makes its own senders wait rather than dropping — `OutputHandle::push` drops
because a skipped frame is redrawn a fortieth of a second later, and a skipped write is
gone.

**Three counts became gates, and milliseconds did not.** Task 43 explains why a timing
threshold on a shared runner flaps, and a flapping gate gets disabled. These do not
flap: a running show pushes **zero** fixture updates at a browser; a drag of sixty
frames is **one** row in the history; and a settled rig reports **no** universe as
having changed. A fourth candidate, engine messages per cue take, was left out because
its honest bound varies with sequence and capture count, and a gate whose threshold is
arguable gets loosened until it means nothing.

The third one caught something on the way, and the diagnosis is the useful part. It
failed at 9 changed universes — and reported **the same 9** when the observation window
was tripled from four seconds to twelve. A count that does not grow with the window is
one event, not a leak: the rig coming up. So the first second of views is discarded, for
exactly the reason the measurement discards its first window, and the dedup was never
wrong.

**A regression that was not one, and what it found.** With all of the above in place the
full suite came back 1121 passed and 7 failed, against 1123 and none on `main`, every
failure in `tests/roster.rs` and every one a station that "never accepted a connection
in 30s". Three structural suspects were lined up — the coalesced collection broadcast,
the admission router as an extra hop, the deferred write receipts — and all three were
wrong. Roster alone passed, which was worse than useless: it passed alone on the branch
and failed alone on the branch, one run in three, and only a full-suite run against a
full-suite run said anything at all.

What the failing stations were doing was `Disks::new_with_refreshed_list()`, on the
runtime thread, in `StationReporter::new`, for **six and a half seconds** — and on `main`
for a third of one. Same code, same `sysinfo`. The difference was the *directory the
binary sat in*: on macOS the first enumeration of the volumes goes through a
`dispatch_once` in `FSMountGetVolumeUUID` that reads the executable's own directory as
a bundle, `_CFBundleReadDirectory` over every file in it, and the repository's
`target/debug/deps` held 645,585 files and 181 GB where the `main` worktree's held
4,739. `main`'s own roster binary copied into that directory took the same six seconds;
the branch's copied into an empty one took a quarter of one. The branch, built into a
clean target directory, passed the whole suite: **1128 and none**.

Two things are worth keeping from it. The comparison was not like for like — a worktree
is a fresh target directory, and a fresh target directory was the variable — so the rule
is the same target directory on both sides, or the same disk under both binaries. And a
synchronous constructor that asks the operating system questions was a defect on `main`
too, one that a fast machine with a tidy build directory never showed: a station that
blocks its own runtime for the length of a sensor read spends a test's connect budget
before the test begins, and a budget that is barely enough on this machine is none at all
on a slower one. The probe is a thread now, and the reporter reads its latest answer off
a `watch`; the first row waits for the first reading, and no row after it waits for
anything. No test's budget was raised.

**What is left, deliberately.** 3D placement went to `scene-editing`, where it belongs:
moving things is a new capability rather than fidelity, and it changes the show rather
than the picture. Instancing the fixture bodies waits for a reason to exist. And
`--measure-browser` is its own mode rather than part of `--measure`, because a page
drawing five thousand fixtures competes for exactly the CPU that run holds still — the
two sets of figures must not be read side by side, and it says so where they are printed.

```
scripts/demo.sh --measure --release --size 5000    # what a frame costs, with its spread
scripts/demo.sh --size 5000 --cues 60 --slice 0.02 # one axis at a time
scripts/demo.sh --measure-browser --release --size 5000   # the page's own figures
cargo test -p pult-backend --test counts           # the three that are gates
cd frontend && npm test                            # the evaluator corpus and the helpers
```

### 52. A show is a folder, Save is a version, and the console opens onto a welcome screen

`showfile-management` and `showfile-assets-folder` together, because the second was
never a separate question — the entry said so — and both fall out of the same four
decisions, taken with the user on 2026-09-03.

**1. A showfile is a folder bundle, `Name.pult/`.** `bundle.toml`, `show.db`,
`assets/<sha256>` and `versions/<id>.db`. The assets left the database because a
version is a copy of `show.db`, and a copy carrying a 256 MB fixture archive would
cost that per save; as files, fifty versions of a show hold one copy of each mesh.
A `.pultz` — the folder zipped — is the traveling form, because a folder does not go
in an email and on some platforms is not one thing at all.

**2. A version is a replicated row, and the snapshot is each station's own file.**
This is the answer to the question the old entry called the hard part: *is a
checkpoint session-wide agreed or per-station?* It is **both, and they are different
objects**. The row is PERSISTED, so every station knows the version exists, who took
it and when, and undoing the save undoes it everywhere — which is what Ctrl-Z after an
accidental Save should do. The snapshot cannot replicate: it is a copy of *this*
station's `show.db` at that instant, and a station that joined afterwards never held
that state. So each station copies its own when a `versions` row lands, and publishes
the LOCAL `versions_here` — which is the only way a panel can honestly say "not on
this station" about a peer's version.

The entry also guessed wrong about the mechanism. **Revert is not an oplog rewind.**
The log is pruned on task 37's retention, so yesterday is not reachable through it and
never will be; a version has to be a whole-file copy. The row keeps its `clock` all
the same, because a future *diff between two versions* has to anchor on something, and
a timestamp across machines with unsynchronized clocks is not it.

**3. Four demo shows, generated in Rust at open time.** Haunt, Theater, Club and
Festival. The demo was a Node script driving a running station over the WebSocket,
which is right for the *measurement* rigs and cannot be a button: somebody opening
this console for the first time has no Node, no repository and no terminal.

**4. With no show argument the console starts with no show open.** Which turned out to
be a real state worth building rather than an absence: the engine, the sync layer and
the HTTP server all run, against a database that is never written anywhere, and the
asset store is the one part with nowhere to put anything — so it is the one part that
says no. The welcome screen is served over the same socket the show would be.

**Opening a show is this station stopping and another one starting in its place.** A
station is built around one showfile from `start` down — the pools, the engine's
state, the asset store, the plugins the roster asked for — so `Console` is the process
around it: it keeps the configuration, pins the port the OS gave out so a `--port 0`
console does not move every time somebody opens a show, and starts the next station.
The `show.*` calls are RPCs rather than commands, because which showfile a console has
open is nobody's to undo and must not be told to a peer; they answer `{ok: true}` and
*then* the station stops, which the client sees as the disconnect it already handles.

**The identity moved to the machine.** It was already meant not to travel with a show,
and a folder is far easier to drag onto a stick than a file was. A station is now told
where its id is — `Config::identity`, `PULT_IDENTITY`, or the config directory — so a
copied bundle no longer clones the console that made it.

### The traps

**Three things held a resource past the station that owned it, and all three looked
like a console that never came back.** `JoinHandle::abort` lands at the task's next
suspension point, so the HTTP listener was still bound when its replacement tried to
bind it — shutdown now *awaits* what it aborted. The sync accept loop was a spawned
task holding its own listener, so it is selected beside the event loop and dies with
it. And `axum::serve` hands each connection to a task of its own, which is not a child
of the future that accepted it: aborting the server left every open WebSocket talking
happily to a station that had stopped, with the page still saying "Connected" and
subscribed to an engine that no longer existed. A station now tells its sockets it is
going.

**A snapshot has to contain its own row.** The copy waits on a `WriteJob::Barrier`
rather than on the version's own receipt — the writer's queue is ordered, so a barrier
submitted after the upsert lands after it. Getting that backwards makes every restore
quietly forget the point it restored to. Shutdown waits for the checkpointer *after*
the engine, too, since the engine holds the only handle and a `VACUUM INTO` aborted
mid-copy leaves half a snapshot and a connection the pool close is about to wait on.

**Restore always leaves an orphan, by construction.** The "Before restoring…" version
is taken *after* the database being put back was written, so its row is not in that
database. `versions::reconcile` reads the row back out of the snapshot's own `versions`
table and re-creates it — otherwise the safety net an operator reaches for when the
restore was a mistake is a file with nothing naming it.

**Seeding a demo inside `start` made the console unreachable.** The listener is bound
before the demo runs, so the port *accepted* and then answered nothing for as long as
two hundred writes took — the worst of the three states a console can be in. Demos are
seeded on a task beside the server.

**A version's name must not carry a time.** The station would have to format it in UTC,
and it would sit in the list beside its own row rendered in the reader's local time,
disagreeing with itself by an hour or nine. `Version::named()` answers whether an
operator gave it one; the browser decides what an unnamed one is shown as.

**A copy is a new show to the network.** Two bundles carrying one `show.id` find each
other over mDNS, decide they are one show and merge — so an operator who copied a show
to try something out would watch it land back on the original. Save-as writes a new id.

**And a demo that wrote its own rotations aimed three rigs at the back wall.** A
fixture's own axis is −Y, so zero rotation *is* hanging, and `{90, 0, 0}` written
meaning "hanging" is a quarter turn away from it. `Transform::facing` already existed
and does the decomposition properly; the demos now say which way a light points as a
direction and never write an angle. Found by the user looking at the result, which is
the only way it could have been.

### What came with it

**A stock catalog.** A `SceneObject` with no mesh draws an empty group, so a truss a
console made for itself was invisible and its lights hung in the air. `pult-schema`'s
`catalog` names a handful of standard pieces — F34 in three lengths and a corner,
stage decks, wall panels and flats — with their dimensions; `pult-codegen` emits the
table to TypeScript so there is one of it; and `frontend/src/lib/stock.ts` draws them
procedurally, one merged geometry per id however many are in the rig. The MVR importer
deliberately never guesses one: a drawing's object says what it is with its mesh, and
picking an `f34-2m` because the name said "truss" would put a measurement into
somebody's rig that nobody measured.

```
cargo test -p pult-backend --test shows      # opening, saving, restoring, traveling
cargo test -p pult-backend --lib demo        # every demo hangs together, and points down
cargo test -p pult-schema --lib catalog    # and the pieces are the sizes they are named for
cd frontend && npm test                      # the reload rule, and what a card says
cargo run -p pult-backend                    # → the welcome screen
cargo run -p pult-backend -- --demo festival --show /tmp/F.pult
```

### 53. Three rigs looked at, a viewer that draws when there is something to draw, and a switch that says so

The user opened the four demos from task 52 and looked at them, which is the only
review a demo can have. Four things came back, and a fifth was found on the way.

**1. The Theater's booms were horizontal.** `truss_run` runs along X and the booms
were two more of it, with their lanterns stacked in the air beside them. A boom is a
run of truss stood on its end, so `kit::boom` is the same run with its handle turned
a quarter about Z — and a lantern on it has to be written *in the boom's frame*,
since a fixture's position is relative to what it hangs off, rotation included.
`kit::on(parent, world_offset, world_direction)` does that inversion once, so no
show file hand-inverts a rotation: the demos still say where a light is and which
way it points in world terms. The demo test now composes through `world_transform`
before asking whether a light points down, which is what it should have been asking
all along, and checks that nothing hangs *inside* the bar it is clamped to.

**2. The Club's washes floated beside the truss.** Hung 600 mm off the bar in Z. Now
a mover and a wash by turns along it, all at `HUNG_BELOW` — 350 mm under the center
line, which is the chord square plus a clamp, and the one figure every demo uses.

**3. The Festival was two hundred of one thing, all on at once, in cues that meant
nothing.** It is now five kinds — profiles out front, spots and washes by turns over
the stage, a row of blinders on the downstage truss looking at the crowd, beams and
LED strobes along the back wall, a floor package standing on the deck, and a wash
tower each side — in a layer per system, and **seven playbacks** each with a short
stack of looks that ends in *Out*. Five come up in a look and two (the blinders, the
floor) sit at nothing until Go, because a rig where everything is asserted at once
is a rig where nothing reads. `the_club_and_the_festival_come_up_running` had
asserted that *every* sequence was running; it now asserts that something is moving,
and a second test that something is waiting.

**4. The GPU was pinned at 100% on the Festival and at 40% on a dark Theater, on an
M4 Max.** Three things, each of which was true on its own:

- The view drew at the display's rate, which on a ProMotion display is a hundred and
  twenty a second, whether or not anything had changed. It now draws **at most sixty
  a second and only when there is something new to see**: the camera moved, the rig
  changed, or the picture animates on its own clock (a lit beam with haze in it, a
  strobe). "Changed" is worked out by comparing this frame's attributes against the
  last frame's rather than by watching a store, because the output store ticks every
  frame whether or not a value moved. A settled dark rig now costs **nothing**, and
  the panel prints *idle* rather than a rate for frames it did not draw.
- Every fixture was an instance of the beam mesh, lit or not, and an unlit cone
  whose fragments all `discard` is still a cone that is rasterized. Only lit beams
  get an instance now, packed from the front.
- The canvas was rendered at the display's full device pixel ratio. That is now a
  view setting, defaulting to 1.5.

And the one that was *not* true, found by measuring. The beam fragment shader — four
octaves of value noise per fragment, over a hundred and forty overlapping additive
cones — was the obvious suspect, and it is not the cost. Measured on this machine
with `EXT_disjoint_timer_query_webgl2` on a 960-px-wide panel: the beams are 5 ms of
a 5.4 ms frame; drawing them at 1×, 1.5× and 2× gives 4.9, 5.4 and 6.5 ms; four
octaves of haze against none is the same number; 1,536 triangles per cone against 64
is the same number; but 10, 40 and 140 lit beams give 1.1, 3.1 and 5.7 ms, and
single-sided unblended cones 2.8 ms. So the cost is neither per pixel nor per
triangle nor per instruction: it is **per blended layer stacked on the same tile**,
which is what a tile-based GPU serializes. That finding is a candidate,
`beam-overdraw`, below — the lever is how many cones cover the same pixels, and
neither resolution nor shader work moves it. What did come out free was
`HEIGHT_SEGMENTS = 1`: a cone is straight, so its rings were drawing nothing.

**And the figure the panel showed was the wrong one to feel lag by.** "8.7 ms" was
the gap between animation frames, which a rAF loop keeps up whatever the GPU is
doing; the picture can be several frames behind the pointer while every CPU number
looks fine. The panel now prints both: the page's own work per drawn frame, and how
long the GPU took over it where the browser will say.

**5. Work light.** A `View` sheet on the rig panel: how brightly this screen draws
what no fixture is lighting, and how many pixels it renders. This screen's and nobody
else's — the haze is the show's, because how hazy the room is is a fact about the
room, and a work light is not — so it sits in `localStorage` beside the layout, in
`frontend/src/lib/stores/view.ts`, and every rig panel on the screen reads the one
store.

**6. Opening or closing a show showed "the console stopped answering", twice.**
Opening a show is the station stopping and another starting in its place, and a page
that treated that as a lost console drew three screens in a row for one act: the
stopped-answering cover after its 600 ms grace, a reload, then "connecting to the
console". Now it is one screen. The menu and the welcome screen **begin the switch
before they ask** — `beginSwitch("opening Festival")` — so the cover is up before
the socket goes, and the switch is kept in `sessionStorage` so the reloaded page
comes up already saying it. It ends when the station answers `/api/config` and this
tab is staying put, which is the hook `watchStation` now offers. And the tablet at
the back of the room, on somebody else's socket, is *told*: the station's stop signal
carries **why** (`ShowSwitch::describe` — "opening Festival.pult", "closing the
show", "restoring a version") and the socket's send task writes it into a close frame
with code **4001**, so a page that did not press the button draws the same screen.
Any other close code is still a lost console and draws as one.

### The traps

**The send task holds the sink, so only it can say goodbye.** The socket loop and
the send task both watch the stop signal; the loop drops the last sender into the
send task's queue at the same instant the signal fires, and a `select!` that took the
closed-queue branch first hung up with no farewell. The two-page test caught it on
the first run — one direction got the reason and the other did not — so the reason
is checked on *both* branches.

**A hidden tab has no animation frames.** Half a morning of "the readout says idle
while the picture animates" was Chrome pausing `requestAnimationFrame` in a tab
whose window was occluded — the browser extension used to drive the page could
screenshot it but not unhide it. Every figure above was taken in a headed Chrome
launched by Playwright, where the window is on screen; nothing measured through the
extension's tab is worth anything, and neither is a `--measure-browser` run in
headless Chromium, whose GPU is SwiftShader.

**A single-precision record compared against a double is never equal.** The
last-frame record is a `Float32Array` and the value is a `number`; compared raw, a
rig that has not moved "changed" every frame and the Theater drew forever. Through
`Math.fround`.

```
cargo test -p pult-backend --lib demo      # the booms, the clamp distance, what is running and what waits
cargo test -p pult-backend --test shows    # a switch still opens, closes, restores
cd frontend && npm test                    # the close code, the patience, what the screen says
cargo run -p pult-backend -- --demo festival --show /tmp/F.pult   # and look at it
```

### 54. A second look, and a cue is the stack up to it

The user looked again at task 53's work. Four corrections, one of which was a
playback bug that had nothing to do with the demos, and two questions answered below
as a candidate rather than as code.

**1. Haze density meant nothing at 0.** The number mixed the turbulence folds into a
beam that was drawn in full regardless, so a clear room still showed every beam and
the scale read as arbitrary. It now means what it says: the haze is the only reason a
beam can be seen in the air, so density is first how much of the beam shows — none at
0, all of it at 1 — and then how much of the folds. The default is 1, because a rig
view that draws no beams is the more misleading picture of the two, and a designer
lighting a clear room turns it down.

**2. The cyc batten's cells hung in the air past its ends.** Every system was spread
over ten meters whichever bar it hung on, and the batten is nine. A bar carries its
length now and a system is spread over all but the last half meter of it.

**3. The work light slider took the camera home.** The effect that builds the scene
read the view store for the pixel ratio, so a change to *any* view setting rebuilt the
renderer, the camera and the controls. Read untracked now; a separate effect keeps
both settings applied. And the range was wrong: it is 0–100% now, blackout to house
lights up, with 40% the view as it was first drawn.

**4. Going back from cue 5 to cue 1 in the Theater left the side booms on.**
`start_cue` applied a cue's own captures and nothing else, so a parameter a later cue
had brought in stayed where that cue put it — playback had no notion that a cue is
the *stack up to it*. `Playback::take_cue` works that out from the show rather than
from memory: the latest capture of every key over the cues up to and including this
one. A capture tracked in from an earlier cue is left alone if that cue's fade or
effect is already what is driving the parameter — which is every forward Go, so
nothing that used to happen changed — and otherwise started with the taken cue's
times. A key only later cues capture goes home over the cue's down time, unless
another sequence that is on could drive it, the same exception a release makes.
Jumping *forward* over cues applies what they set on the way, which is also what a
tracking console does and also was not happening.

The choice worth stating: this is **tracking** playback, not cue-only. A cue that
names four channels is the look of every cue before it with those four changed. The
Theater demo's blackout still has to zero everything explicitly, because tracking
never releases a key on its own; only jumping to a point in the stack before the key
was ever captured does.

### The traps

**The demo tests said the Theater hung together, and it did — in every cue's own
captures.** No test drove a stack backwards. `a_cue_is_the_stack_up_to_it` now does,
in both directions.

```
cargo test -p pult-backend --lib playback   # the stack, both ways, and what another sequence keeps
cargo test -p pult-backend --lib demo       # the batten holds its cells
```

### 55. Four ways to draw a rig

`render-modes`, built the day it was asked for. A mode is what a screen *draws*, so
it lives beside the work light in the per-screen view store and is a row of four
buttons on the rig panel's View sheet. Nothing is rebuilt on a switch: `dress` puts
materials and visibility flags on things the scene already has, and the change costs
one frame.

- **Wireframe** — where is everything. Every truss, deck and imported mesh in one
  wire material *per panel* (the stock materials are shared by every panel on the
  page and are not edited in place), the bodies as wire in their own tint, and a
  line per fixture from the lens to where the beam lands, in its color, never
  fading to nothing so an unlit head still says where it points.
- **Cones** — where is everything pointing. The same instanced cone under a
  six-line fragment shader: flat, alpha-blended, no haze, no attenuation, nothing
  added. A hundred cones crossing stay a hundred cones.
- **Real** — what is in the air. The beam shader, unchanged.
- **Photoreal** — what a camera would see. The scene into a half-float target with
  four samples of multisampling, bloom above white, and ACES over the *sum*, which
  is the one thing that stops crossing beams going to flat white: a blue and an
  amber added in floating point and rolled off stay a color. This is the
  post-processing chain task 51 stayed away from, here for the one thing only it
  can do.

Measured on the Festival at 1.5×, GPU per frame: wireframe 1.1 ms, cones 3.4,
real 5.2, photoreal 8.3. The cones figure confirms `beam-overdraw`: the cheapest
possible fragment shader over the same cones is still two thirds of the beam shader's
cost, so the cost is the layers and not the arithmetic.

### The traps

**A `$state` proxy swallows a plain field.** The scene object was `$state`, and
writing `scene.mode = …` through the proxy stored the value in the proxy's own map,
where the render loop — holding the object itself — never saw it. The lights and the
pixel ratio had worked through the same proxy only because three.js instances are
class objects and escape proxying. `$state.raw` now, with the reason beside it.

**A linear frame is not a screen.** Everything written as a screen value on the
plain path — the clear color, the grid's gray, the beams' strength — came out
brighter through the output pass, which encodes linear light to sRGB on the way
out; the first photoreal frame had a gray sky, which looked like too much bloom and
was not. The clear color is converted, the grid takes a `uLinear` uniform, and the
beam material has a `uGain` the photoreal path sets to a half.

**Bloom at a wide radius is fog on the lens.** 0.45 strength at 0.3 radius lifted
the whole frame from its widest mip. 0.22 at 0.1, threshold 1.3: a halo round a lamp
and nothing across the sky.

```
cd frontend && npm test        # the mode survives storage and refuses one it does not know
```

### 56. Where the missing ten hertz went

`connector-frame-rate`. Task 51 measured the Art-Net connector drawing at **29 Hz**
where `Frames::DMX` asks for 40, on a frame costing 4.77 ms of a 25 ms budget, and
said that nothing yet named what was holding the rate down. Nothing in the entry's
list of suspects turned out to be it. The instrument that answered it was a probe on
the output loop that timed each arm of the select and the lateness of each wake, which
took ten minutes to write and is the only reason this was not a search.

Two causes, roughly two thirds and one third, and neither is the frame.

**The station's own health report made the engine re-push the entire rig.**
`state_version` was one counter over the whole show, bumped by every write and read by
`push_output` to decide whether the connectors needed telling. But a station writes its
own `stations` row every two seconds and its output status every second — figures about
a processor, which cannot reach a lamp — so an idle console handed its connectors an
identical patch one to two times a second. At 5000 fixtures that push costs **116 ms**
inside the output loop, rebuilding `Patch` for a rig nothing had changed, and no frame
can be drawn while it does. That is a sixth of every second.

Now there is a version **per collection**, and each consumer names the collections it
reads: `OUTPUT_COLLECTIONS` is the three `push_output` hands over, `PLAYBACK_COLLECTIONS`
is what `playback_pass` reads. `version_of` sums them, so both call sites stay a single
`u64` comparison. The list is beside the read it belongs to, and the failure mode of
forgetting to add a collection is a rig that stops updating — which is why the second
test below exists and why the fallback is *everything*: a write nobody can attribute to
a collection (a registered command, a snapshot, a showfile loaded) counts as all of them
having moved, which is what the single counter always assumed.

**And lateness was compounding into the rate.** `schedule` measured the next deadline
from `Instant::now()` at the moment the loop woke, which is the deadline *plus* however
late the wake was. Nothing wakes on time — 2.4 ms of timer granularity and scheduler
latency was the steady figure here — so every frame carried the sum of every lateness
before it, and a 25 ms period was really a 27.4 ms one. Measured from the deadline that
fired, the same 2.4 ms is jitter about a fixed rate.

**29 → 40 Hz**, exactly what `Frames::DMX` asks for, at 5000 fixtures and at 500. The
frame itself did not change and was never the problem: it is still about 4.5 ms, still
94% evaluating, still under a fifth of budget. Which also leaves `parallel-render`
exactly where task 51 left it — there is now *more* headroom, not less.

### The traps

**Chaining deadlines carries the old period with it.** The first version was
`(due + period).max(from)`, which is right until a connector changes gait: a settled DMX
line waits 800 ms between keep-alives, so the deadline chained off one is up to 800 ms
away and the first frame of a cue would arrive after the light had got where it was
going. The rule is a clamp, not a floor — never earlier than now, never more than one
period from now — which fixes the gait change and keeps the short-of-frame case, where
the chained deadline is already in the past and drawing again at once is the honest
answer.

**A version counter narrowed until it says nothing is far worse than one that says
everything.** The first is a rig that silently stops updating; the second is only slow.
So the gate is a pair, and the second half asserts that an operator taking a fader still
reaches the wire.

**The frame cost never showed any of this**, and could not have. `began.elapsed()` wraps
`plugin.send`, which is the right thing for it to measure and is why 4.77 ms was honest
all along. Everything found here was in the *gaps between* frames — a push that blocks
the loop, a deadline that drifts — and nothing that measures the work inside a frame can
see a frame that was never asked for. The Hz column was the only thing that could, and
it had been printing the answer since task 51 with nobody able to say what it meant.

```
cargo test -p pult-backend --lib engine::tests::pushing_the_rig   # what makes the engine push
cargo test -p pult-backend --lib connectors::tests               # and when the next frame goes
scripts/demo.sh --measure --release --size 5000                  # 40 Hz
```

### 57. A universe list that is a routing

`universe-routing`. `OutputConfig::universes` documented itself as "which universes to
send" and no connector had ever read it. `carries()` was the predicate for the field
and `OutputCoverage::of` was its only caller, so an output configured for universe 1
transmitted all seven, and the Outputs panel's gap warnings, its "Add sACN output for
universe 1" button and its whole model of coverage described a routing nobody
implemented. Found by task 49's throughput figure — an sACN output configured for one
universe reporting two and a half universes' worth of packet per frame — and made
plainly visible by task 50, whose wire panel listed every universe in the show under an
output carrying one of them.

The entry asked which way to make it honest, gate the send or delete the field, and the
answer is the first: **the field means what it says now, and it means it in `render`.**

**Which is where the entry's own prediction was wrong.** It named the dedup cache as
the trap and concluded that the filter belonged at the send, on the grounds that
filtering in `render` "would change what the evaluation costs per output and make two
outputs on one station render the patch twice". Two connectors on one station render
the patch twice either way — `send` is per plugin and always was — and changing what
the evaluation costs per output is not the trap, it is the entire benefit. Task 51
measured evaluating at **94%** of an output frame at 5000 fixtures, and the ordinary
reason to write a universe list down is to split a rig across two interfaces. Gated at
the socket, both halves of that split cost what the undivided rig cost and the split
buys nothing but tidiness. Gated in `render`, an Art-Net node carrying four universes
of fifty-nine evaluates a fifteenth of the rig.

`render_carried(patch, now_ms, carried)` builds only the universes the output carries
and skips any parameter none of whose bytes have somewhere to go; `render` is it with
an empty list. The cache concern was real but narrower than the entry read it: what
would be unsafe is filtering *after* `UniverseCache::needs_send`, which would record a
universe as sent that never reached the wire. Filtering before it means a universe the
output does not carry never enters the cache at all — which is also what makes the wire
viewer stop offering universes the connector is not carrying, since `observe` reads
that cache and nothing else.

**Every kind obeys it, an OpenHaunt output included.** Its gateway half unicasts sACN,
which is a universe on a wire like any other, and a field honored by two connectors
out of three is the same defect in a smaller place. `OutputCoverage::of` was brought
into line in the same move: it now asks one question of every kind — is there an enabled
output *carrying this universe* — where it used to judge Art-Net and sACN by the filter
and OpenHaunt by its mere existence.

**One predicate, in one place.** `carries` is now a free function over a slice beside
the method, because the thing that has to obey the filter is a connector, and a
connector is handed a wire and a list rather than a whole `OutputConfig` — it has no id,
no name and no station to care about. The panel's coverage warnings and the socket
disagreeing about what an output carries is precisely the defect this field lived with
for as long as nobody read it, and two implementations is how it would come back.

Small things worth knowing. A connector takes its list *after* construction
(`carrying`), the way `OutputManager::watchable` takes its viewers: what a socket is
bound to and what goes through it are separate questions, and thirty tests about packet
format have no opinion on the second. `same_wire` already counted `universes`, so
editing the list at half past six rebuilds the plugin and the fresh dedup cache puts the
first frame out at once. And the filter is per universe rather than per fixture, because
a head with a separate dimmer break sits in two spans that need not be on one node.

```
cargo test -p pult-backend --lib connectors   # what each connector carries, and what it renders
cargo test -p pult-schema --lib output        # and what coverage makes of it
```

### 58. The SDK learns the schema, and the wire is left alone

`typed-plugin-sdk`. Introspection was the only way a plugin knew anything about the
show, and it is the right *wire* and a poor thing to program against: the schema
arrives as JSON, a plugin walks it by hand, and every path is spelled
`&["cues", id, "fade_in_ms"]` with nothing checking a character of it. `pult-codegen`
now writes `plugins/sdk/src/generated/` from the same two inventories the frontend
proxy comes from, so `data::cues().nth(3).fade_in_ms().set(4000)` is that same call
with the compiler on it.

**The wire does not change, and that is the whole design.** Task 35 wrote down why the
WIT cannot carry entity types — a component's imports are stamped with the package
version and a record's fields are part of every signature using it, so a `Cue` gaining
a field is a breaking ABI change, and since task 34 a show carries its plugins between
machines. So the typing is a *source* convenience over an unchanged
`data.set(path, json)`: a bundle built against schema-of-Tuesday still loads on a
station from schema-of-Wednesday, and the one call that names a path that station has
not got fails there. The entry asked whether that message was good enough to be the
failure mode of the whole layer; it is now, because the read says which path and which
type it wanted rather than letting `serde_json` say "invalid type: null".

**Introspection stays, and the reference plugin is the proof.** Typed accessors are
what was known at *build* time. `host::entities()` is what **this** station has now,
including collections the SDK never heard of — and `command-line` still builds its
entire grammar out of it, still writes `host::set(&[table, &id, field], …)` for a field
an operator named at the prompt, and could not be typed if anybody wanted it to be. The
part of it that *was* typed is `store`, which is the plugin's longest write and the one
that builds whole entities: a `Cue` with its captures and the sequence's list of them,
previously nine hand-spelled JSON keys with `entry.get("fixture_id")` under each.

### What EntityMeta does not know

The entry assumed the inventories were enough, the way they are for the frontend. They
are not, and the reason is worth keeping: **`EntityMeta` carries field names and
lifecycles, not shapes.** The frontend gets its shapes from ts-rs, which is a second
exporter running inside the schema's own compilation; there is no equivalent pointed at
Rust. So the field types are read off `pult-schema`'s own source with `syn`, and that is
the only reflection here — the set of entities, their tables, their commands and their
lifecycles all still come from the inventories.

Which forces the second half: **the types are a mirror, not a dependency.** The plugins
workspace compiles to `wasm32-wasip2` and `pult-schema` carries sqlx, tokio and
inventory — the same wall `pult-render` was split out over in task 44. `schema.rs` is
therefore 106 types transformed out of the Rust that defines them, reachable-set only,
so a wire viewer's `UniverseFrame` and a helper with a lifetime on it are not in it.

**`pult-render` is the exception and is a path dependency.** Mirroring it would have
made a plugin's `ParameterValue` a different type from the station's, which is exactly
the drift the crate exists to prevent — and its own doc has said "compiled twice:
natively for the station, its connectors *and its plugins*" since it was written. So
the plugins workspace now has one path dependency into the console's, and
`schema.rs` re-exports rather than copies.

### The traps

**A mirror carries shapes and cannot carry code.** Three schema types write their
`Default` by hand: `Transform` rests at scale **1** and not at scale 0,
`FixtureAddress` at universe 1 channel 1, `Rate` at 1 Hz. Keeping `#[derive(Default)]`
on the mirror would have compiled and been wrong — a plugin patching a fixture at scale
zero — so the generator computes, by fixpoint, which types can still derive it: a type
loses `Default` if it holds a type that lost it *directly*, an `Option<Transform>` or a
`Vec<Transform>` being fine. Losing the derive is a compile error at the plugin
author's desk. Silently defaulting a transform to nothing is not.

**A `#[serde(default = "some_fn")]` names a function the mirror has not got**, and the
function reads a constant that reads another. Rewritten to a plain `#[serde(default)]`,
which differs only for a key that is *absent* — and the station serializes every field
it has, so nothing on the wire can tell.

**A `DateTime<Utc>` is a string on the wire and is one here**, as `Timestamp`. A date
library in every guest for a value a plugin passes back or prints is weight for nothing.

**Derives have to precede the attributes they introduce.** `#[serde(tag = "type")]`
emitted above `#[derive(Deserialize)]` is "derive helper attribute is used before it is
introduced" — an error the schema's own source never sees, because a human writes them
in the other order without thinking about it.

**It is checked in, and a test says so.** `OUT_DIR` was the alternative and the entry
already preferred this: it keeps the plugins workspace buildable without the console's,
and it means a plugin author can *read* what a `Cue` carries. That is worth exactly as
much as the guarantee that the two agree, so `cargo test -p pult-codegen` renders the
SDK and compares it against the files — a field added to the schema and not regenerated
fails in CI rather than at somebody's desk.

**And it costs a plugin that ignores it 1.6 KB.** Measured on `store-probe`, which
touches neither module: 111,520 bytes against 113,158. The types are types and the
accessors are one-line wrappers, so `lto` takes what nothing calls.

```
cargo run -p pult-codegen -- generate        # writes plugins/sdk/src/generated/
cargo test -p pult-codegen                   # and the checked-in copy is what it writes
cd plugins && cargo test                     # the paths a typed accessor builds
cargo test -p pult-backend --test plugins    # a station running the rewritten `store`
```

### 59. A cue that eases into its mark

`fade-curves`. Asked for on 2026-09-04, and the mechanism was already there:
`ParameterCapture::easing` has carried `Step`, `Linear`, `EaseIn`, `EaseOut` and
`EaseInOut` since task 44, both compilations of the evaluator honor it, and
`testdata/driven-values.json` holds them to each other. What was missing was anybody
to write one. The store menu set it per capture at store time and defaulted to
`Linear`; the cue editor did not show it; every demo wrote `Linear` outright. So the
console could ease a fade and no show ever did, and the Club's `Center` and the
Festival's `Fan` — position cues, both of them — ran linear into their marks and
stopped dead, which reads as a fault rather than as a move.

**Three steps, and they are the fade times' own three steps.** A capture's curve wins,
then the cue's, then the show's default for that parameter. Exactly the order
`start_capture` already resolved `fade_in_ms` in, resolved on the same line, out of one
function — `FadeCurves::resolve` in `pult-schema` — because playback, the cue editor and
anything asking what a cue is about to do would otherwise each decide it, and three
readings of a rule disagree only on the cues nobody tested.

**Which needed a value that means "said nothing".** `Easing` has a `Default` and it is
`Linear`, so a capture saying `Linear` and a capture saying nothing were the same
value, and no default above it could ever reach one. Both are `Option<Easing>` now, on
the capture and on the cue, and the reading is the honest one: a cue stored before
there was anything to inherit from says `Linear` outright and goes on running linear,
because that show *did* run linear and a curve appearing in it because a default
changed underneath would be this console rewriting somebody's cue.

**The show's default is per group, not per kind and not one.** One curve for a whole
show cannot be right — a cue that dims a lamp and moves a head wants both answers —
and one per `ParameterKind` is a setting nobody fills in, twenty-four rows deep with
`Gobo(2)` in it. `FadeGroup` is five: intensity, position, color, beam, and everything
else. The pair that earns the split is the first two, and the default says so — position
eases in and out, everything else stays linear, so a show that never opens the panel has
dimmers behaving exactly as they always have and heads that move like heads.

`FadeGroup::of_key` takes the *key* rather than the kind, because the two callers hold
different halves: a capture knows its `ParameterKind`, and a release letting go of a
parameter knows only the string it is letting go of. `parameter_key` bridges them, which
is what keeps it one implementation. It splits at the colon, so two gobo wheels are one
group rather than `Gobo:2` falling through to `Other`.

**A release takes the show's curve too**, and that is not a stretch: letting go of a
mark is a move, nothing above it can say otherwise, and the alternative was every
release running linear for ever with no way to ask for anything else.

**The demos say nothing and get it.** `kit::capture` writes `None`, so every position
cue in all four rigs eases without one of them naming a curve — which is the test of
whether the default is in the right place, and a demo writing `Linear` would have been
a demo that could never show what the setting does.

The show's copy is seeded from a station preference the way `home_fade_ms` and
`haze_density` are, and for the third time the same argument: two stations running one
cue with the heads easing on one desk and running linear on the other is a disagreement
the audience can watch rather than a preference. Settings shows both halves.

### The traps

**A picker that says "inherited" is a picker nobody uses.** The first store menu had
the per-capture curve reading "(cue)" and the cue's reading "(show)", which is accurate
and answers nothing: an operator deciding whether to override wants to see what they
would be overriding. The capture's row now *names* the curve it would take — resolved
in the browser through the same three steps — and only the cue's says whose answer it
is, because the show answers differently per parameter and printing one of them would
be printing the wrong one for half the cue.

**Update was throwing away timing, and had been all along.** `updateEdit` passed `[]`
as the cue's existing captures, so every Edit → Update reset each capture's fade time,
delay and curve to nothing. Invisible while everything was `Linear` and zero; the
moment "said nothing" stopped meaning "linear" a test that had passed for months
failed. The programmer holds values and no timing at all, so the cue's own captures are
the only thing that knows — they go in now, and *replace* goes on meaning which
parameters the cue holds rather than what their timing is.

**The SDK mirror cannot carry a hand-written `Default`, and `#[serde(default)]`
outlives the derive that answers it.** `FadeCurves` rests at eased position, so it
writes its own `Default`, so `tools/pult-codegen/src/sdk.rs` drops the derive on the way
into `plugins/sdk` — which is documented and deliberate. What was not handled is the
*container* attribute: `#[serde(default)]` on a struct makes its derived `Deserialize`
require `Default`, and keeping it over a dropped derive is a generated crate that does
not compile. `field_attrs` had this rule one level down since typed-plugin-sdk landed;
`container_attrs` is the same rule for the type itself. The failure mode matters — a
dropped derive is a compile error at a plugin author's desk, which is the point of it,
while this was a mirror nobody could build anything against.

**And `show` gained a required column, which refuses older showfiles by name.**
That is the designed behavior and not a reason to move `SCHEMA_GENERATION`: the stamp
is for a *shape* that changed, and the additive pass plus the required-column check
already say "this showfile predates show.fade_curves" and name it. Two hand-written
`INSERT INTO show` statements in the test suite had to learn the column, which is the
whole cost.

```
cargo test -p pult-schema --lib types::show     # the groups, the defaults, the three steps
cargo test -p pult-backend --lib playback       # and what a cue actually fades on
cargo test -p pult-backend --lib demo           # no demo pins a curve, so all four inherit
cargo test -p pult-codegen                      # the mirror still compiles
cd frontend && npm test fade                    # the browser's copy of the same three steps
```

### 60. Five places to look from

`camera-home-presets`. The rig view opened wherever `fohCamera` put it and an operator
flew back by hand, which on a tablet with `camera-controls` is a slow way to answer
"what does the front look like". Four computed shots and a fifth that follows the
selection, and **none of them costs any schema at all** — which is why this was at the
top of the list rather than in it.

**Framed from the rig's own box, and fitted to the tile.** `frontend/src/lib/camera.ts`
is the arithmetic: a bounding box over the placed fixtures *and* the scene objects, and
a distance worked out from the 50° lens. Both lens angles, not one — the horizontal
half-angle of a perspective camera is `atan(tan(fov/2) · aspect)`, and the one that
needs more room wins — so the same button frames a five-fixture demo and a
two-hundred-head festival, on a portrait tablet and on a wide monitor.

**`fohCamera` became the front preset**, rather than sitting beside it. Two buttons for
nearly the same view is clutter, and worse, "where it opened" and "Front" being
different places is exactly the confusion the presets exist to remove. So there is one
front view, it is what the panel opens at, and it is what the button gives back — eye
height and all, because the spec calls the house "the primary operational perspective"
and it is meant to look like the room rather than like a plan drawn in perspective.

Three of the four carry a decision worth writing down. **Plan is not exactly
overhead**: a camera looking straight down has nothing to resolve its own roll, and the
view rolls to whatever the maths picks, so it stands a couple of degrees off. **Section
looks from stage left**, so the stage is on the left of the frame and the auditorium on
the right, which is how a section is drawn. And the box **reaches the deck** for the
rig — a rig hung at six meters over an empty floor is still a room with a floor in it,
and a front view framing only the bar is a picture of a bar.

A **hidden layer** is not framed, and that is the one place the box has to be told
what to hold rather than reading the map it is given: `objectsById` is deliberately
unfiltered, because a light hangs where its truss is whether or not the truss is being
drawn, so composing a chain needs every object. Framing needs the *drawn* ones — a
front view standing back for a truss nobody can see is standing back for empty air.

**Focus is the one that leaves the angle alone.** It frames what is selected from where
the camera already is, changing only the distance: an operator who picked three heads
wants those three heads, not a view swung round to the front of them. It is also the
one place the box must *not* reach the deck, since one head at six meters would
otherwise be framed with six meters of air under it — so that is a parameter and both
callers say which they mean.

Two `rig` tiles can be open at once, each with its own renderer and controls, which the
shape here already handles: a shot is a value the panel is handed rather than a camera
anything in `camera.ts` holds, and the buttons call into one viewer through its own
bound instance.

**What is left is the saved preset, and its question now has an answer.** "The
designer's view" is a thing a team shares, so it is show data beside `layouts` — the
same split layouts already make, where the arrangement is the show's and which one this
browser is looking at is not. It is not built because nobody has asked for one, and the
four that cost nothing were always the part worth having first.

```
cd frontend && npm test camera     # the box, the fit, and the five shots
```

### 61. A rig you can build

`SceneObject::catalog` and the pieces to draw arrived with task 52, and task 47 built
the entities and the views before that. What was missing was any way for a **person** to
put one in a room: objects arrived by MVR import and nothing else, so a console that had
never imported anything had nowhere to hang a light. This is the editor — one task, the
whole of it, which was the user's own choice over slicing it.

**Two defects fell out of reading for it, and both are fixed.** A stock piece exported to
MVR as an **empty group**: `as_child_node` wrote `GeometryRef`s and symdef instances and
never read `catalog`, and MVR has no primitive — `GeometryNode` is `Geometry3D(file) |
Symbol(symdef)` — so a rig built here and opened in Vectorworks was a room full of
nothing. A from-scratch rig is *all* stock pieces, so that was the whole rig. And the
unlayered export fallback was called **"Patched here"**, which is true of a fixture and a
lie about a truss somebody drew; the name is now "Not on a layer" and the uuid is
unchanged — still a v5 over the old string — so a re-import of an older export updates
that layer rather than leaving a second one beside it.

Decided in a nine-round grill on 2026-09-04. The table is the entry's answers.

| Question | Answer |
|---|---|
| What a 2D view is | An **orthographic camera in the rig panel**. One editor, one gizmo, one hit test. Projection is a toggle beside the presets; plan and section default to it. Ortho plus the ¾ preset is an axonometric for free. |
| Stock geometry | **One implementation**: the station generates `.glb` from `catalog.rs`, the browser loads it through `geometry.ts`. Exported bytes are drawn bytes. |
| Where the bytes come from | `stock_glb(id, &properties)`, a **pure function called at runtime**. `GET /stock/{id}.glb`, strong ETag. No asset store, no replication, nothing to go stale. |
| Format | `.glb` — the real corpus has 151 of them against 2 `.3ds`, and `GLTFLoader` was already here. |
| Round trip | The symdef uuid is a v5 over a name carrying the piece id and its canonical properties. **This console restores `catalog`**; anyone else sees an ordinary symdef with a mesh. |
| Selecting objects | **Its own store** beside the fixture `SelectionQuery`, so `at 50` never has a truss in scope. |
| Parented drags | **Invert once**, in `scene.rs` and `scene.ts`, with cases in `testdata/transforms.json`. |
| Verbs | Place, move, rotate, **scale** (objects only), duplicate, delete, per-object **lock**, numeric entry. |
| Runs and snap | A 0.5 m grid (per browser, Alt bypasses) **plus typed connectors** on every piece: like mates like, and the rotation comes out of the mating. A **`+` handle on every free joint**, opening a menu of what will go there — same-kind only, the piece already present first and holding the focus, so laying a run is one press and a row of Enters. |
| Corner | A **six-way box corner**: six `TrussEnd`s, one per face. Which makes a spigot kind unnecessary — a base plate is one truss end pointing up, a top plate one pointing down. |
| Fixture on truss | A stored **`Fixture::mount`** — `{chord, along, roll}`. Two degrees, which is what a clamp has. |
| Meshed (MVR) truss | Snaps off the mesh's bounds as **one** chord. Truss-to-truss snapping stays catalog-only. |
| Properties | `SceneObject::properties`, **typed per piece in `catalog.rs`**. A deck declares `leg_height`; an imported object has an empty map. |
| Delete with children | **Ask**: delete them too, keep them where they are, or cancel. Counts named, one gesture either way. |
| Duplicate | The subtree with fresh uuids, one grid step over, the copies patched after the rest. |
| Multi pivot | **Operator-placed**, starting at the selection's center, forgotten on reselect, shown for one object too. |
| Placement | **Drag from the Pieces panel** onto the canvas, landing on a **work plane** whose height and depth that panel holds. |
| Align | Distribute, space-by, align-to-axis; along the bar for co-mounted lights, world space otherwise. |
| Where the editor lives | **Panels, not sheets on the rig's toolbar** — see below. |
| Raster plan | The shown `StagePlan` is the rig view's floor already, and now carries its own turn and opacity — so an ortho plan is a tracing surface. |
| Default layer | **"Stage"**, created inside the first placement's own gesture. |

Out of scope and named: a pipe *across* a truss, snapping the pivot to features, a scale
gizmo on fixtures, connectors declared on imported meshes.

**A piece says where it connects, and that is the whole snapping rule.** `StockPiece`
gained `connectors`, `chords` and `properties`. A `Connector` is a point, an outward
facing and a `ConnectorKind`, and two of them mate when their points meet and their
facings end up opposite — which is what a bolt does, and the reason the *rotation* comes
out of the snap rather than being one more thing to get right by hand. Like mates like
and nothing else, so a deck edge never catches a truss end however close it is dragged.
`crates/pult-schema/tests/stock.rs` states that over the whole catalog: every pair of
like joints, every piece against every other.

**Free is worked out from the geometry, not from a field.** Two pieces are joined when
their joints are in the same place facing opposite ways, which is what the snap put them
in — so a run of four sections offers a `+` at each end and nowhere in the middle, and it
goes on being right when somebody deletes a section out of the middle. There is nothing
to keep in sync because there is nothing kept.

**The geometry moved to the station, and that is what fixed the export.** `stock_glb` is
a pure function over the same table `stock.ts` used to draw cylinders from; `/stock/{id}.glb`
serves it with a strong ETag over the bytes and `must-revalidate`, so a browser asks once
and downloads when the console is upgraded. Deliberately **not** an asset: the store
refuses a write with no show open and the welcome screen still draws a rig, a generated
mesh that outlived the code that made it would be a stale asset nobody could explain, and
there is nothing here a peer holds that this station cannot make in a hundred
microseconds. Determinism is a gate — the ETag, the archive entry name and the symdef
uuid all rest on it, so no map is iterated, every position is rounded to a micrometer,
and the tests generate every piece twice.

One trap it found, and it is a measurement rather than a taste: **a brace's end cap is
square to its own axis**, so a zig-zag starting exactly at the end of a truss puts 7 mm
of tube past it, and a "one meter" section measures 1.014 m. The bracing is held back
half a brace from each end. Not cosmetic — the length is what a rig is set out from, and
the bounds test is what caught it.

**A light is clamped, and the browser is what writes that down.** `Mount { chord, along,
roll }` is two degrees where a placement has six, and every one of the other four would
take the light off the truss. It does *not* replace `position`: both are written
together, because resolving a mount on an imported truss means measuring its mesh and
only `geometry.ts` ever loads one. So the browser is the writer for every parent,
catalog piece or drawing alike, and `testdata/mounts.json` is what keeps its arithmetic
equal to `Mount::transform`'s. `HUNG_BELOW` moved into the schema and became 205 mm —
measured from the **chord** rather than from the bar's center line, which on an F34 is the
same 350 mm every demo used before there were chords to hang off.

**And a re-import reads the clamp back off the geometry.** MVR has nowhere to say a light
is clamped to a bar, only where it is. Where the parent is a catalog piece and the light
is sitting *exactly* where one of that piece's clamps would put it — a millimeter, because
the number came out of this console's own arithmetic on the way out — that is what it is
on. A truss out of a drawing gets none, because its chords come off its mesh and a station
guessing there would be guessing.

**A run is still the unit.** The demos' `kit::on` went through `Mount::transform`, which
turned up the thing the old hand arithmetic was hiding: a boom's lantern was 450 mm out on
a notional sidearm, and a mount has no sidearm — so it is clamped to the chord facing
center stage with a **roll** that pushes the body out along it. The demo test that says
nothing hangs *inside* the bar it is on is what found the half of that which was wrong.

**Two selections, and they must not be one.** A `SelectionQuery` is a question about the
rig and `at 50` means the fixtures it answers; a truss in that scope would be a truss an
operator could put at fifty percent by accident. So `selectedObjects` is its own store,
clicking a light clears the pieces and clicking a piece clears the lights, and empty space
clears both — which is the only gesture that can, since neither selection can speak for
the other.

**The gizmo is attached to a pivot, not to an object.** Four selected trusses have no
single transform to drive, and rotating them about their own average center is almost
never the move where rotating them about the corner they meet at almost always is. So the
pivot is operator-placed, starts at the selection's center, and each frame of a drag
applies the pivot's **delta** to every selected object — one rule for one object and for
forty. The delta is measured against where the drag *started* rather than against last
frame, because a per-frame delta accumulates rounding across a two-second drag and ends a
rotation a degree from where the readout says.

Two costs found while building it. `objectChange` fires per pointer event — well over a
hundred a second on a trackpad — so the writes are coalesced to one per animation frame;
a write per event is a socket doing nothing else for the length of the drag. And working
out which joints are *free* composes every visible piece's placement and compares every
joint against every other, which per frame would be the frame budget: it is a `$derived`,
so it happens when the rig changes, which is when the answer can differ.

**A locked piece is still pickable.** Lock takes away the gizmo and not the ability to
click on something and read its name and its layer — a piece you cannot select is a piece
you cannot find out about, which is not what anybody meant by locking the house rig.

**The editor is panels, and that was the user's correction.** It was built the way the
entry described it: a toolbar across the rig with Pieces, the object's numbers and the
align strip opening out of it as sheets. Every one of those took a row *above* the
canvas, so opening one pushed the picture down — and the picture is the thing somebody
is aiming a pointer at, so the next click landed somewhere else. It is also what made
the hand tests so awkward to write, which was the tell.

So there are four panels now — **Pieces**, **Rig tools** (import and export, the gizmo's
three modes, duplicate, delete, line up), **Objects** and **Object** — and the rig's own
toolbar keeps only what is about *looking*: follow, the floor, what a frame cost, and
where the camera stands. The View settings stayed on it and became a menu that hangs
*over* the picture rather than a sheet above it. A **Scene** layout preset puts the five
of them together. They read the same stores the viewer does, so each works with no rig
tile open and with two.

Two things followed from the split. The gizmo's mode became a store rather than the rig
panel's own state — the buttons and the viewer are different panels now, and two rig
tiles should no more be in two modes than at two work heights. And the delete prompt is
mounted at the **root of the app**: it can be reached from Rig tools, from the Objects
list and from the rig's Delete key, and a modal owned by any one of those would be
missing from the other two.

**`scene_objects` had no list, which is what the Objects panel is.** It was the one
PERSISTED collection with no panel: Layers counted what was in each layer and never named
it, so the only way to reach a piece was to click it — and a `Group` has no geometry at
all, so a truss run's own handle could not be clicked on principle. It is a tree by
parent, because a run is a handle with its sections under it, and an object whose parent
has gone turns up at the top rather than nowhere.

**The `+` opens a menu rather than repeating the piece.** It was "another of these",
with the alternatives on the right button — which is right nine times in ten and wrong in
a way that costs an undo the tenth: a run of truss is as often turned by a corner or
stood on a plate as it is continued. The menu leads with the piece that is already there
and gives it the focus, so the common case is still one press and a row of Enters. It is
also checked **before** the move gizmo, because the two overlap — a joint is at the end
of a piece and the translate arrow points that way, and the arrow is scaled in screen
terms so it reaches the end at some zooms and past it at others. The knob stands 180 mm
out along the joint's own facing, which both clears the arm and reads as "the next one
goes here".

**And a selected piece is outlined.** A truss is a line of tubes and a selected one was a
slightly bluer line of tubes: nothing in the picture said where it *ended*, which is
exactly what somebody about to drag it needs. It is drawn as the box it occupies — the
same invisible box the pointer finds it by, so the extent is measured once and the
outline cannot disagree with the hit test.

**Three defects the tests could not have found, and a headed browser did.**

*A truss is mostly holes.* Four chords and a zig-zag, and a click on the middle of one in
plan goes straight between the chords and hits nothing — so picking a bar meant hitting a
50 mm tube, which on a twelve-meter frame is three pixels. Every drawn piece now carries
an invisible box for the pointer to find, sized off what was actually drawn rather than
off the catalog, so the deck's origin-at-the-top needs no second telling. It rests on
one fact: three's `Raycaster` tests an object's *layers* and never its visibility, so an
invisible mesh costs nothing to draw and is still found. And it has to be measured
**before** it goes in the group — `Box3.setFromObject` answers in the parent's space, and
measuring it afterwards put every box at twice its truss's own offset.

*A handle that is drawn and cannot be pressed.* The gizmos are rebuilt every tick and a
fresh `Object3D` has an identity `matrixWorld` until something updates it — normally the
renderer. But this view draws only when something changed, so on a settled rig no frame
follows, and a raycast then finds every handle at the origin. The pan and tilt rings have
had this since task 51 and got away with it, because moving the pointer sets `hovered`
and that marks the view dirty. `drawGizmos` now updates the two groups itself.

*Every truss drew as a box — but only in dev.* `vite.config.ts` proxies the prefixes the
station serves, and `/stock` was not one of them. An unproxied prefix does not 404 there:
it returns the SPA's own HTML, so `GLTFLoader` got a page where a `.glb` should have been,
failed, and `geometry.ts` handed out the placeholder cube it is supposed to hand out for a
mesh it cannot read. The built frontend was right the whole time, which is why nothing
caught it. A prefix the station serves has to be listed in that proxy or dev quietly draws
something else.

*And the gizmo could be pressed and would not drag.* The press handler runs in the
**capture** phase on the element the canvas sits in, so it sees every press before
`TransformControls`, which listens on the canvas itself — and a `stopPropagation` there
means the gizmo never hears its own drag. Worse, a press on an arrow with nothing solid
behind it fell through to "empty space", which cleared the selection and took the gizmo
away mid-grab. It now stands aside when `gizmo.axis` is set, which is the gizmo's own
hover state from the pointermove before: asking the thing that knows rather than
raycasting the handles a second time.

*And the stock mesh arrived after the effect that asked for it.* It used to be built
synchronously; a download is not. The drawing effect re-runs whenever the rig changes, and
its teardown cleared a `live` flag that the arriving mesh then checked — after which the
object was already in `built.objects` and was never loaded again, so the truss was simply
missing. The guard is now the *group*: it is removed only when the object goes, which is
the thing actually being asked.

**What a `+` builds is a sibling, not a group.** The entry proposed making a run out of a
`Group` the way `kit::boom` does. It does not, and on purpose: a `Group` has no geometry,
so it has no pick box and cannot be taken hold of — a run wrapped in one would be a run
nobody could drag. Shift-clicking the sections and dragging moves them together, which is
the same gesture with nothing to explain. A `Group` is still what an MVR import and the
demos build, and making one pickable is what would have to come first.

**Deleting asks a real question.** Not a confirmation: deleting a bar because it was the
wrong length should not take six lanterns with it, and deleting a truss because the whole
thing has gone should, and nobody can guess which. *Keep them where they are* writes each
child the placement it had in the world and clears its mount, inside the same gesture as
the delete — so either answer is one Ctrl-Z.

**And a duplicate is patched after the rest, not on top of it.** There is no "unpatched"
for an address to be, and two fixtures at one address is a rig where half the lights do
the wrong thing and nothing says why. So a copy takes the next free address in its own
universe, rolling into the next when one is full, and loses the numbers on its label,
which are the operator's to decide. A fixture on an OpenHaunt node keeps its address,
because that address is a *serial*: there is no next one.

`SCHEMA_GENERATION` is 4.

```
cargo test -p pult-schema                          # the corpora, the glb, the joints
cargo test -p pult-backend --test mvr_corpus       # a from-scratch rig, out and back
cargo test -p pult-backend --test counts           # a dragged truss is one row
cargo test -p pult-backend --lib demo              # every demo still points down
cd frontend && npm test                            # inverses, mounts, snapping, the editor
```

### 62. Paperwork that says what it does not know

The rig had to leave the console as paper. This is the sheet set: A3 with a title block
and a grid frame, viewports at a stated scale, labeled plan heads, and tables of
weight, power and counts — designed against a real Vectorworks set for a musical in the
Alte Kelter, four sheets whose Fixtures plan labels every head with its name, its unit
number and its `universe/address`.

**The entry said "a read-only plugin over introspection" and that was half right.** The
tables are arithmetic over rows a station already holds, so they went to the station:
`pult_schema::types::paperwork::table` behind the `paperwork.tables` RPC, callable from
a plugin, the command line and curl. The *drawing* could not go there and could not go
in a plugin either — a WASM guest has no meshes and no file output, only
`frontend/src/lib/geometry.ts` ever measures a mesh, and a plugin panel would have
shipped a second copy of the rig renderer to draw a truss. So the split is not a
compromise: it is where the two halves actually live.

**One drawing model, rendered twice**, which is this repository's own idiom applied to a
page. `paperwork/drawing.ts` holds lines, polylines, text and images in paper
millimeters; `svg.ts` renders it for the preview and `pdf.ts` for the file, and the
PDF's entire conversion is one y-flip handed to `drawSvgPath`'s own transform. There is
no SVG-to-PDF converter, deliberately — that would be a third implementation of the page
with its own opinions, and it is what would make the file differ from the preview
somebody approved.

Two things were briefly written twice and are now written once, which is the part worth
carrying forward. **Clipping** belongs to the model, not to each renderer: Liang–Barsky
for lines and Sutherland–Hodgman for fills, so a truss half out of a viewport is cut
identically in both and a test can assert it. And **`textOrigin`** resolves anchor and
baseline for both, so the SVG always writes `text-anchor="start"` — SVG could resolve it
and PDF cannot, and letting each do it its own way is the same defect one level down.
Both were noticed within an hour of being written, which is roughly how long it takes to
type the second copy.

**The rule the whole thing is arranged around: nothing prints a bare total.** A
per-truss loading is a number somebody hangs a truss on. `Totals` carries what it could
not account for beside what it summed, and `Totals::weight_label` is the one place that
becomes text — so `≥ 412 kg nominal` and `412 kg` are different claims, `—` is what a
total with no figures says (zero would read as a rig that weighs nothing), a table
filtered by layer captions what it left out, and a plan that could not place twelve
fixtures says so in its margin. On the theater demo, whose types carry no physical data,
the loading table honestly reads `≥ 400 kg nominal` and names all 38 gaps.

**Catalog weights are nominal and say so.** `StockPiece::weight_kg` is a round figure
for the class of part, taken at the heavy end because the direction to be wrong about a
load is upwards; `SceneObject::weight_kg` overrides one; and a total resting on entered
weights is printed differently from one resting on the catalog.

**Waiting turned out to be part of correctness.** `geometry.ts` returns a placeholder box
for a mesh it cannot load — right for a rig view, wrong for a rigging plan, where a box
is a drawing of something that is not there. The first exported PDF had *no trusses on
it at all* and said nothing about it, because the offscreen renderer was captured two
animation frames after it mounted and two frames is not a download. So the export polls
`pendingGeometry()` and then refuses, naming what did not arrive.

Four more defects the first real export found, each with a reason worth keeping.

- **A picture viewport captioned itself `1:0`.** The fix is not a guard: a raster is
  fitted by the rig renderer, which this code did not choose and cannot read back, so an
  orthographic picture *has* a scale and this is not the thing that knows it. It prints
  NTS.
- **The axonometric came out as a near-black rectangle.** A rig view is a dark studio and
  A3 is not. A captured line mode now clears to white and dresses its models in flat
  gray; *real* and *photoreal* keep the dark ground, which is not an inconsistency,
  because a beam is additive light and there is no version of one on white.
- **Swapping the fixture bodies' material threw once a frame.** The per-frame update
  writes `emissive` on it and a `MeshBasicMaterial` has none. They keep their own
  material, which is already the right gray for a sheet.
- **Label de-collision pushed a label onto its own head.** Four lanterns on a boom are
  one point in plan; splitting the vertical push sends the lower label down onto its
  symbol, `clearOfHead` lifts it back, and the two rules chase each other until the
  passes run out. Pushing only upwards is both stable and what somebody arranging the
  sheet by hand would do.

**A rendered viewport stands in a state, and the state has a time.** The first version
took a bare list of cue ids and the user caught the hole in it immediately: a cue sampled
the instant it is taken is the state *before* it, so a five-second fade up from black
renders black and an effect renders with every head at the same phase. So a `CueShot` is
a cue *and* how long it has been running, defaulting to five seconds, and each demo names
its own — the club's movers at six seconds and its color chase at twelve, because the
chase runs at a quarter of the beat and at six would still be near the pink it started
from. Sampling both at one instant is the obvious thing and makes half the rig look
static.

Nothing is taken. `paperwork.cueValues` tracks the stack with `cue::tracked_through` —
extracted from playback's own Go, so a sheet cannot draw a state the console would not
produce — and evaluates the fades and effects it would have started. Fades run from
**home** rather than from now, so the same sheet exports the same picture whatever the
rig happens to be doing.

**Every demo type now has a weight, a power figure and a size**, and every demo a filled
title block. Not decoration: the tables are honest about what they cannot account for, so
a demo whose types said nothing exported `≥ 400 kg nominal` with all thirty-eight
fixtures listed as unknown — the feature working correctly and the demo failing to show
it working. The Theater loading table now reads 704 kg and 26.1 kW with nothing missing.
The sizes pay for themselves twice over: a generic plan head is drawn from
`dimensions_m`, so a cyc batten is now a meter wide on the plan and a profile is not.

**A 2D viewport can dimension each bar.** `Dimensions` with a datum — left, right or
center — because every crew measures from somewhere different and a drawing dimensioned
from the wrong end is one somebody measures wrong from. Three things were wrong first.
The chain is measured **along the bar in its own frame**: measuring the projected page
distance gives a number that shrinks as the truss turns. It is grouped by **what the
lights hang off**, which is the `Group` handle and not the sections under it — the first
version iterated the pieces and drew nothing at all, because no fixture is parented to
one. And the running figures are a proper chain with the figure at its own tick, not
twelve dimensions from the datum stacked on one line, which is what the first one looked
like. One unit per bar, decided by its longest figure, because "8500, 9500, 10.50 m" is a
conversion in the middle of a bar.

**And a defect the tab I was testing in hid.** Every wait in the render path was a bare
`requestAnimationFrame`, and a backgrounded tab is served none — so an export interrupted
by switching tabs parked until the mesh wait gave up thirty seconds later and reported a
failure that had not happened. Racing each frame against a timer fixes it; the renderer
never needed the frame, since `captureFrame` draws synchronously.

**A sheet is laid out on the sheet.** Blocks are dragged and resized on the preview,
through an overlay of handles rather than anything inside the SVG — the drawing is a
*rendering* of the model, and interaction inside it would mean the thing being dragged
was the picture. Two clamps make that safe and they are the same clamp twice: a
rectangle dragged through itself stops rather than turning inside out, and a block
dragged off the paper keeps a corner on it. Either way what you would otherwise get back
is a block that draws as nothing and can never be grabbed again to fix it.

A drag is one gesture and one write per animation frame, which is what `stores/editor.ts`
already does for a truss — and `Sheet::blocks` is one column, so every one of those
frames rewrites the whole array rather than one transform. That is the more demanding
case, so `a_dragged_sheet_block_is_one_row` joined the counts test beside the truss it
was modeled on.

`Fit` **snaps to a standard ratio** rather than printing what a free fit came to — the
reference sheet prints 1:35, which no rule measures. One font is shipped and measured
through fontkit for both renderers, with **no metric fallback**, because a second answer
to "how wide is this string" is a page laid out differently on the tablet than on the
desk it was signed off from.

**Scope, narrowed by the user mid-design and better for it.** No magic sheet, no channel
hookup, and no new `Fixture` fields: a hookup wants purpose, circuit, gel and gobo, none
of which exist, and adding four columns to sell one table is the wrong trade. Patch,
loading, power and counts, as PDF and as CSV — the CSV carrying the same notes and the
same `≥`, because a spreadsheet's own SUM over the column would otherwise produce a
confident number nobody checked.

**The sheets are seeded into a new show rather than being built-in presets**, which is
the opposite of what `layouts` does and was the user's call. Two consequences, recorded
because they will be asked about: a showfile that exists today opens with no paperwork
and there is no action that adds it, and a show made this week never picks up a later
version's better default sheets. Adding `Show::production` and `FixtureType::plan_symbol`
also means an older showfile is **refused by name** — which is the additive pass's own
check doing exactly what it was built for, and is why `SCHEMA_GENERATION` is unchanged.

`SCHEMA_GENERATION` is 4.

```
cargo test -p pult-schema paperwork                # the tables, and what they refuse to say
cargo test -p pult-backend --test counts           # a dragged block is one Ctrl-Z
cd frontend && npx vitest run src/lib/paperwork    # both renderings of one page
cd frontend && npx vitest run src/lib/stores/paperwork   # dragging, and naming a sheet
cargo run -p pult-backend -- --show Rig.pult --demo theater   # → the Paperwork layout
```


### 63. A rig that goes out while it is still being drawn

MVR could leave this console and arrive in it, as a file somebody exported and somebody
else opened. MVR-xchange is the other half: the same scene, moving between a console and
a previz and a CAD seat over the network, as it changes. The entry had been waiting on
"there is no scene to share", which task 61 answered — a console can now build a rig out
of the catalog with nothing imported at all.

**The entry's own description of the work was wrong, and finding that out was the first
half hour.** It said "mDNS discovery and a WebSocket, which this codebase has both of".
DIN SPEC 15801 defines *two modes* and they do not combine: TCP mode is mDNS discovery
plus a framing of the protocol's own — a `778682` magic, a version, a package number and
count, a payload kind and a 64-bit length, all big-endian — and WebSocket mode is
ordinary DNS to a URL somebody hosts, with JSON in text frames and files in binary ones.
The free lunch was half a lunch: `mdns-sd` was already here for `_pult._tcp`, and the
framing was new code whichever mode you picked. **Both are built**, on the user's call
mid-design, which is also what made hosting a group possible at all.

**Only the leader is on the wire, and the identity it presents is the show's.** This is
the question the entry named — whether a shared scene is a session in this console's
sense — and the answer is that it is *one client per show*, hosted by whichever station
is leading. If every station advertised, one `MVR_COMMIT` from a previz would arrive at
all of them and each would import the same file into the same replicated show: three
plans, three gestures, racing. So `station_uuid` is a v5 over the show id and
`StationName` is the show's name, which means a failover reads to a peer as one console
that moved rather than one that vanished and another that appeared. The specification
asks for a uuid "persistent across multiple start-ups of the same software on the same
computer"; that is written for one application on one desk, and this honors what it is
*for* rather than what it says.

**Which leaves an operator at a follower unable to see a group their own console is in**
— so the leader publishes `XchangeState` down the sync link and every station writes it
to its own LOCAL `xchange` path, and an ask travels the other way with the asking
operator's user id in it. Protocol version 7. The shapes are `LogLines` and `LogRaise`
exactly: one way, unacknowledged, not show state. **Deliberately not a SYNCED entity**,
and the reason is worth keeping — a laptop appearing on the LAN is not an operation, has
no author, and every write of it would be a row in the History panel. The engine logs
every non-LOCAL write to the oplog, so a "SYNCED state object" is not a thing that
exists; the LOCAL path plus a push is what it has to be.

**Committing is deliberate and applying is one act.** A button and a required comment —
an empty one is a commit nobody can tell from the last — and the whole rig, never a
subset and never targeted: `ForStationsUUID` is honored on the way in and always empty
on the way out. Applying sends the request, waits for the archive and runs the *same*
import `POST /api/import/mvr` runs, attributed to whoever clicked, from whichever station
they clicked at. So it is one gesture and one Ctrl-Z, and `read_rig`/`write_rig` moved
out of the two REST handlers into `interop/mvr` so the socket and the HTTP route cannot
disagree about what an export contains.

**A live sequence is a warning and not a refusal.** `xchange.apply` answers
`{needsConfirm, running: [...]}` rather than acting, and the panel asks. A console cannot
know whether the house is in, and a rule that refused while anything was live would
refuse all afternoon — a sequence is parked live during exactly the iteration this
feature exists for.

**The commits live beside `preferences.toml`, not in the showfile.** A commit announces a
`FileUUID` and a `FileSize` and the bytes move later, possibly to a station that joins
tomorrow and reads the history out of `MVR_JOIN` — so the archive has to still exist,
byte for byte. The content-addressed asset store would have given replication and the
`.pultz` for free, which is exactly wrong: every commit ever made would ride in the file
and across the link carrying the show. Regenerating on demand would answer a request for
last Tuesday's commit with today's rig, which is a lie with the right uuid on it. The
limit is a **count** rather than a byte budget, because a count is what the panel shows
and what an operator can reason about.

**And this station announces what it holds, not what it once made.** After a failover the
new leader has the show's commit list and none of the old leader's files, so the history
gets shorter and every entry in it is real. `ours` and `here` are separate fields for
that reason, and `load_our_commits` reads the cache rather than trusting memory.

Three things were wrong first and are worth carrying forward.

**A TCP station's address comes from mDNS and from nowhere else.** A message arriving
over TCP comes from the *ephemeral* port the sender dialed out of, and every interaction
in that mode is a short connection — so `remember` was overwriting a discovered listening
address with a socket that was dead the moment it closed, and a commit was being announced
to a closed port. `Known::dialable` says which addresses can be opened, and discovery is
the only thing that ever sets it in TCP mode.

**A station that comes up already settled must still say so.** The ordinary case — the
exchange switched off — changes nothing on the manager's first look, took the "nothing
moved" early return, and left every panel showing a default `XchangeState` with no reason
in it. Found by a test asking a switched-off station why it was off and being told
nothing.

**And `MVR_NEW_SESSION_HOST` is answered `OK: false`.** In this protocol `true` means "I
have moved", and this console has not: an unauthenticated station on the LAN naming a
host to connect to is a redirect, and the answer is a prompt in the panel with the sender
and the URL in it. Saying so is more use to the asker than a lie in either direction.

The specification disagrees with itself in four places, and every one of them is somewhere
a strict parser would refuse a message the document itself prints. All four are read both
ways and written the table's way, with a corpus case pinning each: `MVR_LEAVE`'s station
field is `FromStationUUID` in the table and `StationUUID` in the example; `MVR_REQUEST`'s
`FromStationUUID` is an array in the table and a string in the example; `MVR_COMMIT`'s
example omits two fields the table has; and the package field order is listed
count-before-number in Table 66 and number-before-count in the byte layout under it. That
last one is invisible in an unchunked message — number 0 of count 1 is the same bytes
either way round — which is what makes it the one a reader would never find.

`pult-mvr-xchange` is a crate of its own, on the user's call over folding the codec into
`pult-mvr`: serde, uuid and thiserror, no IO, no MVR content — not one field of a message
carries any, and the archive crosses as an opaque buffer. So the corpus is testable with
no station near it, the way `pult-gdtf`'s is.

What has *not* been proved: any of it against grandMA3 or Vectorworks. The TCP half can be
checked at a venue in an afternoon; a group this console hosts has no second
implementation anywhere, and these tests are the only thing that will ever have exercised
it. `SCHEMA_GENERATION` is unchanged — `Show::mvr_xchange` is an added field, which the
additive pass handles and which refuses an older showfile by name, as designed.

```
cargo test -p pult-mvr-xchange                     # the messages, the framing, the corpus
cargo test -p pult-backend --lib xchange           # the rules, and two consoles over TCP
cargo test -p pult-backend --test xchange          # two stations, hosting and joining
cd frontend && npm run check
```


### 64. Two consoles that agree what time it is

Every fade, every effect and every cue's `went_at` is anchored in an absolute
millisecond, and nothing stores what a parameter is doing — it is worked out, per
consumer, by evaluating those anchors against *now*. Which is exactly right on one
station and wrong on two: the anchors replicate to the millisecond, the clocks they are
read against do not, and station B evaluating station A's three-second fade runs it out
by however far B's clock is from A's. Silently, with every individual value plausible.
`types/sequence.rs` said "two stations still agree because they agree on the anchors they
replicate, not on their clocks", and that sentence is only true if the clocks agree.
Nothing was disciplining them: a show LAN with no route to the internet is ordinary on an
isolated Art-Net network, and there is no NTP on it.

**PTP was researched and refused, and the survey is the part worth keeping** so nobody
does it again. `statime` is the only real Rust PTP stack and it ships exactly one working
port — `statime-linux`; anything else is "implement a suitable binary yourself", meaning a
`Clock`, the two PTP sockets, the timers and packet timestamping, per platform. Kernel
timestamping is `SO_TIMESTAMPING` and Linux-only; macOS has no general equivalent, its PTP
living inside the AVB audio stack, and Windows has it on some NICs and statime consumes
none of it. `clock-steering` is Unix and wants `CAP_SYS_TIME`, so **a console cannot steer
the OS clock anyway** and would hold PTP's answer as a software offset — which is the
estimator's architecture, reached after three platform ports. And an isolated show LAN
usually has no grandmaster to sync to, so the console would be electing one: the design
below, expensively. An output frame is 25 ms and a fade is seconds. If
`timecode-workflow` reopens this, it will be for sub-millisecond alignment against
*other departments*, which is a different question from this one.

**So: the leader's clock is the show clock.** No anchor records which station wrote it —
`live_fades` carries a `t0` and nothing else — so there is nothing to correct against on
read, and one reference is what removes the need for one. Every station estimates over
every peer link and *applies* the leader's. The estimator is `ws/clock.ts`'s, to the
millisecond: stamp the question, halve the round trip, keep the sample whose round trip
was shortest rather than averaging, and publish on the first rather than the fifth. The
two are held together by `testdata/clock-offset.json`, read by `pult_schema::clock`'s
tests and by `ws/clock.test.ts` — the rule this repo applies to everything written twice.

**A dedicated exchange that bursts, not a stamp on the heartbeat.** `ClockPing`/`ClockPong`
at protocol version 8. The heartbeat was the obvious carrier and is the wrong one: it runs
every five seconds, so a best-of-five estimate is *twenty-five seconds* away, and a station
joining mid-show has a rig to drive on its first frame. These are answer-driven — the
answer asks the next question — so a burst finishes in five round trips, and then the link
goes quiet for thirty seconds. A peer answers with its own **show** clock rather than its
machine one, which is what makes a promoted leader's bias propagate with no field carrying
it.

**The correction lives inside `now_ms()`,** one process-wide offset, so playback, the
connectors, the `at` a Go carries, a log line's `at_ms` and the answer a browser syncs
against are all corrected at once. The browser inherits show time with no protocol change
and `ws/clock.ts` is untouched; task 48's cross-station log interleave got better for free.
And the arithmetic deliberately does not feed back on itself: a sample compares the
reference's *corrected* clock against this machine's *raw* one, so the answer is the whole
offset every time rather than a residual added to whatever is applied.

**Three bands, and never backwards.** Under 20 ms is the estimator's own noise and applies
directly. Above 1 s is not drift but a different clock and is stepped. In between it is
walked at 5% of real time — 200 ms in four seconds, the show running 5% fast or slow while
it happens, which is well under a cue's perceptual floor and far less visible than a step.
A backward correction is *never* stepped at any size: it would fall before a landed fade's
`t1` and start a parameter that had arrived moving again, which nothing else in the
evaluator can cause. `now_ms` was already monotone-from-a-base precisely so a stepping
system clock could not jump the rig mid-cue; correcting it towards a reference puts that
hazard straight back unless the correction is disciplined, and the bands are that
discipline.

**A promoted leader keeps the offset it had.** It stops correcting and holds what is
applied as a standing bias, so the show clock is *continuous* across a failover and
nothing in flight moves — a fade lurching at the exact moment a console fails being the
worst available time for one. The consequence, written down rather than discovered later:
after a failover show time is no machine's wall clock but a timeline the session carries.

**Before there is an estimate: apply zero, and say so.** `consoleNow()`'s rule — say
nothing until you have one — is right for a browser and wrong here, because a page can
show a gap and a lamp cannot. So a station with no offset goes on driving its rig at its
own clock, warns when it enters that state, and says so continuously in its row. Losing
the link does **not** forget the offset either: the leader's clock did not change because
a cable did, and forgetting would mean stepping to zero and back — two corrections where
the truth is none. It is kept, `measured_at` says how old it is, and a reconnect bursts
again.

**Published as three states, because two of them are zero.** `ClockSync` on the station
row is `Reference | Corrected | Uncorrected` plus the figure and whether it is still
converging. A station that *is* the clock and a station that could not measure one are
both adding nothing, and a single `Option<f32>` that meant both would be the
plausible-wrong-number this whole task exists to remove. Beside it, LOCAL, `PeerLink`
gains `offset_ms`: how far that peer's *show* clock is from ours, so a converged link
reads about zero however far either station is correcting its own — the column that
answers "do these two consoles agree", asked per link, the way latency is.

### The traps

**Two stations in one process share the clock, so there is nothing to converge on.**
The offset is process-wide and so is `now_ms`'s base, which makes a test binary's two
stations agree exactly — and worse, a follower applying a correction would move the
leader's reading of its own clock, and the pair would chase each other. So a station can
be told to skew *what it reports* and nothing it applies (`Config::clock_skew_ms`), and
the test skews the **follower**, asserting the leader's measurement of it. The leader
applies nothing, being the reference, which is the second assertion: `a_leader_measures_a_
follower_and_does_not_chase_it` also checks that the process's own offset never moved.

**The corpus had to pin the rule, not a copy of it.** The first version of the band test
reimplemented the three bands inside the test and then asserted against them, which is a
test that passes when the rule is wrong. `Correction::corrected_towards` is pure and takes
the clock as an argument, so the corpus drives the real thing and no test needs a clock.

**A re-estimate mid-slew has to start from where the walk reached.** Re-basing from where
the previous walk *began* makes the clock jump backwards by however far it had got — the
one thing the module exists to prevent, arrived at from inside.

**And `frontend/src/lib/ws/clock.test.ts` already existed.** The corpus block was written
as a sibling file first. Two test files for one module is how a rule ends up asserted
twice and changed once.

**And one that was not a trap of this task's, checked rather than assumed.** A full
`cargo test` failed a multi-station test on two runs out of three — `roster` once,
`shows` once — which is exactly the shape a change to the sync layer would produce. It
was not one: with the whole change *stashed*, the same command on the same target
directory failed a third multi-station test (`logs`), and each of them passes alone and
in a smaller group. So it is load on the machine and not this work, and it is the third
time this repository has had to establish that — see tasks 40 and 46. Worth writing down
because the cheap conclusion was available and wrong: the way to tell a flake from a
regression is to run the baseline like for like, not to re-read the diff.

```
cargo test -p pult-schema --lib clock       # the bands, the estimator, both corpus halves
cargo test -p pult-backend --lib sync       # two stations, and a skew measured over TCP
cd frontend && npx vitest run src/lib/ws/clock.test.ts
```


### 65. Which cable it goes out on

**Nothing in this console said which network interface anything used.** Every service
picked for itself, or let the operating system pick: both mDNS daemons bound every
interface they could find, sACN's multicast left by whatever the route table said —
`IP_MULTICAST_IF` was never set — and Art-Net, sACN and OpenHaunt all bound
`0.0.0.0:0`. A console at a venue has a house LAN, an isolated lighting network with no
route to anything, and often a wifi the tablet is on, and none of that could be
expressed.

**And one of those defaults was not merely unexpressive but wrong.** `infra::local_ipv4`
finds this machine's address by connecting a UDP socket to `8.8.8.8` and reading the
local end back — that is, *the interface with the default route*. It was what a station
advertised over `_pult._tcp` and published as its `sync_addr`. So on a console with a
house LAN beside a show LAN, the address a peer was told to dial for the show was
decided by which cable reaches the internet. It is now the fallback rather than the
answer: a service advertises what it actually bound.

**Six services and a per-row map, because one setting is simpler and wrong.**
`[network]` in `preferences.toml` names the four that bind on their own — `http`,
`session`, `mvr_xchange`, `openhaunt` — plus `artnet` and `sacn`, which bind nothing and
are the fallback an output row takes. A preference and never show data, which barely
needs arguing: which cable is in which socket is a fact about the machine.

An **output** names its own, per station, in `OutputConfig::interfaces` —
`BTreeMap<NodeId, String>`, so different universes go out different cables. A map rather
than one string because the row replicates and `en5` means a different cable on every
machine; one field would be wrong on all but one of them.

**A name or an address, and both are wanted.** `resolve` parses what it was given as an
`IpAddr` first and falls back to a name. The forms cannot be confused, a name survives a
DHCP lease, and an address is the only way to say *which* alias on a NIC carrying both
2.0.0.x and 10.0.0.x — which is an ordinary Art-Net setup, and the case that decided
this. IPv4 only, and a v6 literal is refused by name rather than accepted and bound to
nothing.

**Two absences, two answers, and this is the whole of why no show had to be edited.**
Told nothing falls through to the preference and then to every interface, which is what
this console always did. Told an interface the machine has not got **refuses**, visibly,
because a console silently offering the show network's traffic on the house LAN is the
failure the setting exists to prevent.

**With one deliberate exception, written into `infra/net.rs` where somebody will find
it.** A *listener* — the HTTP server — falls back to every interface with the fault
recorded rather than refusing, because the page is how an operator fixes the setting: a
console that will not serve its own UI because somebody named the wrong cable cannot be
put right from the desk. A listener bound too widely *offers* something; a sender on the
wrong cable *does* something. `Network::bind` refuses and `Network::bind_listener` falls
back, so which a service gets is a choice it makes by name.

**Re-resolved on the probe tick, both ways.** A refused service starts by itself when its
cable appears, and a running one whose cable drops reports the fault without being torn
down — rebinding on a flapping cable loses the stream twice where leaving it loses
nothing. So plugging the show network in never needs a restart at twenty-five past seven.
The output manager reconciles on its own one-second timer for the same reason: a cable
coming or going, and a failover, change what should be running without anything writing
to the show, so nothing else in that loop would ever notice.

**And what a station publishes about its cabling is a collection of its own.** It went
onto the `Station` row first, which was wrong for a reason a measurement made plain: that
row is one reading of a machine at one moment, replaced whole every two seconds, and an
interface list is an *inventory* that changes when somebody plugs a cable in. Carried
there it was **57% of the row** — 2517 bytes against 1081, on a laptop with twenty-four
interfaces of which three have an address — rewritten every two seconds and logged to the
oplog for names nobody had changed. `station_networks` is keyed by the same `NodeId` and
written only when it differs from what was last published, which also makes the
whole-row rule next door exactly true again rather than approximately.

**The picker groups and never filters, and that was measured too.** Hiding interfaces
with no address is the obvious tidy-up and is wrong: the address-less ones on this
machine are `en1` to `en6`, the adapter ports — which is precisely where a show LAN gets
plugged in, and precisely what somebody names before it is configured. Hiding them would
put the re-resolve rule out of reach of the UI, since its whole point is that a cable can
be named before it is ready. And the filter does not sort the noise correctly the other
way: a VPN's `utun` has an address and is never the answer. Ready first, the rest under
*Not configured yet*.

**Restricting an mDNS daemon restricts discovery too, and that is the feature.**
`mdns-sd`'s `IfKind` takes exactly the two forms this console stores. A daemon both
advertises and browses, so a console told to keep the session on the lighting network
will not *find* a peer on the house LAN either — and adopting an OpenHaunt node the
console cannot reach is how a fixture ends up on a cable that cannot carry it.

### What it dragged in, and why it belonged here

Asking which cable an output uses immediately asks which *station* sends it, and that
turned out to be a live defect rather than a new feature.

**Art-Net and OpenHaunt cannot survive two senders.** Art-Net has no priority mechanism
at all, so two consoles sending one universe is a rig that flickers with nothing on any
screen to explain it. `OutputConfig::node_id` being `None` meant *every* station, which
was documented as "useful on purpose for a redundant path" and is nothing of the kind for
those two kinds.

**It is resolved rather than refused, which is the part worth keeping.** `None` is what
every existing show has and is completely harmless on one console, so refusing it would
have broken working rigs to prevent a collision that only exists when a second station
joins. Instead `runs_on` takes leadership and `None` resolves to *the leader* for the two
kinds that cannot share: a lone station is the leader, so a one-console rig is untouched,
and a second station joining silently stops double-sending instead of starting to fight.

**sACN can share, and now says so.** E1.31 has a priority byte — hardcoded to 100 here
since it was written — so several stations sending one universe is defined rather than a
race. `SacnPriority` is `Auto | Manual(BTreeMap<NodeId, u8>)`. Auto is the leader at 100
and every follower in a slot below it, stepping by 10 to a floor of 10; a station absent
from a `Manual` map takes its Auto number, which is the same fall-through rule the
interfaces map follows and for the same reason — being unnamed is being told nothing.

**The slots are self-claimed and sticky, and both halves matter.** Every station sees
every `Station` row, so each takes the lowest slot no station with a *lower node id* is
holding and writes it into its own row: no leader arbitrates, no assignment table
replicates, nothing new goes on the wire, and it converges in a pass because the lowest
id defers to nobody. Sticky because an sACN receiver changing which source it follows is
a visible jump on stage — a joining station takes a free slot and renumbers nobody, and
the slot is remembered in `preferences.toml` so a console rebooting mid-show comes back
at the priority its receivers last heard it at.

**And overlapping universes warn rather than refuse.** Once an output names its own
cable, station A sending universe 1 out `en5` to the stage-left rack and station B
sending it out `en6` to stage-right is a legitimate split — indistinguishable from two
consoles shouting at one rack by anything this code can see, since they differ only in
whether the interfaces reach the same broadcast domain. Refusing would make the split
this task exists to enable unbuildable.

### The traps

**A listener and a sender want opposite answers to the same question**, and writing one
rule for both is the mistake this nearly made. It is stated in `infra/net.rs` rather than
inferred from which function a service happened to call.

**`preload` is test-only and became load-bearing.** The output manager now reconciles on
a timer against `self.configured`, and a stand-in plugin that had been injected straight
into `running` was stopped a second later by a pass that had never heard of it. The fix
is that `preload` records the stand-in as configured as well as running, which is what it
was always standing in for.

**Enumerating interfaces is on the runtime thread, and it was measured before it was
written there.** `infra/stations` records why the disks and the sensors are not: the first
volume enumeration in a process took six seconds against a large `target/debug/deps`.
Interfaces are **0.5 ms for 24 of them, and no slower on the first call than the third**,
so a service can ask on its way up without a channel and a wait. The point is the
measurement, not the number.

**The plugin SDK mirror dropped `Ord`, and a `BTreeMap` field found it.**
`OutputConfig::interfaces` is keyed by `NodeId`, and `keep_derives` kept `PartialEq` and
`Eq` but not `PartialOrd`/`Ord` — so the field compiled on the station and not in a
guest. Ordering is a fact about the data like the rest of that list, and is now kept.

**Two `NOT NULL` columns on `outputs`, and what that does to an existing showfile was
checked rather than assumed.** `SCHEMA_GENERATION` is *not* bumped, because adding a
field is not a shape change — but a file that already has outputs configured is still
refused, by name, by `a_required_column_nothing_filled_in`: the additive pass has to add
a column nullable, so every existing row holds NULL where this build needs a value. That
is the mechanism working exactly as `infra/showfile/mod.rs` describes it, and it fails
loudly with the column named rather than panicking in a generated `from_columns`. A show
with no outputs row opens untouched.

**And the flaky multi-station tests are not this either — established like for like, for
the fourth time.** A full `cargo test` failed `logs` and `roster` under load. With the
whole change *stashed*, the same command on the same target directory failed the same two
binaries with the same shape, and each passes alone. See task 64's own last trap, and
tasks 40 and 46: the way to tell a flake from a regression is to run the baseline like
for like.

### What is not done

**None of it has been pointed at a machine with two real network cards.** A loopback
alias needs `sudo` on a Mac and a second NIC cannot be assumed on anybody's CI, so the
arithmetic is covered by pure tests and the one thing that proves the setting reaches a
socket is `mdns-sd`'s own default: loopback is off unless a daemon is told otherwise, so
a daemon restricted to `127.0.0.1` and one left alone are genuinely on different
interfaces, and one cannot see the other's advertisement. That test asserts the negative
only after the positive fires, since a daemon that finds nothing anywhere proves nothing.
A venue with a real show LAN is what is left.

```
cargo test -p pult-schema network             # resolution, the ladder, the slots
cargo test -p pult-backend --lib infra::net   # the two absences, and a restricted daemon
cd frontend && npx vitest run src/lib/network.test.ts
```


### 66. A recording is a function of time

The first half of `timecode-workflow`: DMX input, the timeline, the track and the
transport. The audio half — playing a file, the waveform, the beat detector, LTC — is
untouched and stays in the entry with its decisions made.

**What went in.** A PERSISTED `inputs` collection mirroring `outputs`, an
`InputManager` beside the output one, a decoder that is the inverse of `dmx/encode.rs`,
a PERSISTED `timelines` collection with events, markers and takes, a transport that is
a replicated anchor, a track codec in `pult-render`, and a fourth layer in `Driving`.
`FollowMode::Timecode` is gone and `SCHEMA_GENERATION` is 5.

**A recording is decoded values, never bytes.** This is the decision the whole shape
follows from. A capture is `(fixture, parameter, value)` wherever it comes from, so
anything arriving on a wire that is going to land in the programmer or in a track goes
through the patch on the way in — byte to value through the mode the fixture is patched
in. Which is what lets a take made off a guest console be played back onto a rig that
has since been repatched, and what makes `input.grab` write `0.749` rather than `191`.
The corpus asserts it as a round trip: render a patch, read the universes back as
values, drive the same patch from those values, require the bytes to be identical.

**Decoding a color is exact on any fixture, and that needed `unmix`.** `r`, `g` and `b`
come from the emitters that are primaries by `primary_channel`'s own rule — the same
rule `derive` passes them through going out — and then every emitter whose received
level differs from what that color would derive becomes an override. So a CMY head,
which has no primaries at all, comes back as three overrides over black; an RGBW head
whose white is somewhere the mix would never put it comes back with the white pinned;
and a plain RGB par comes back with nothing pinned, which is a color an operator can
then edit. Exact by construction rather than by luck, with half a byte of tolerance
because the levels came off a wire as bytes and re-deriving them in floating point does
not land on the same number twice — tighter and every emitter of every fixture would be
pinned, which would make the next color command do nothing.

**`inputs` has no leader fallback, and the universe map is explicit.** An output with no
`node_id` resolves to the leader because Art-Net cannot arbitrate between two senders
and *something* has to send; nothing has to listen, so an input naming no station means
nobody is listening and the panel says so. Falling back would move a receiver's socket
on every failover, which for an input is exactly wrong — the guest console's cable is
plugged into one machine. And `universes` is a `BTreeMap<u16, u16>` from wire to patch,
empty by default: an input that guessed the identity mapping would decode somebody
else's universe 1 straight over the house rig's.

**What arrives never becomes show state.** A universe is 512 bytes forty times a second
per source. The merged images stay in the connector, LOCAL, and are drawn on demand
through the *same* `Viewers` table an output's wire view uses — the input's row id
standing in for an output's. That is what makes a peer's input watchable with nothing
added to either the RPC or the sync protocol, and it is why `OutputView::output_id`
carries an input id without complaint. The panel tells the two apart by which collection
the id came out of, and nowhere else does.

**The merge is priority, then HTP, then a timeout.** Per patch universe, a table keyed by
the sACN CID or — for Art-Net, which carries no source identity at all — the datagram's
source address. Highest priority present wins outright; equals take the highest of each
slot; a source silent for 2.5 seconds is gone. The timeout is what makes a console being
unplugged different from a console sending zeros: the first drops out and lets whatever
else is there through, and the second wins on HTP against nothing.

**A timeline says when; a sequence stays the stack.** An event is a position and a Go
into any sequence, so one song can drive three of them. Running state is a SYNCED
anchor — `running`, `anchor_ms`, `position_at_anchor_ms`, `rate` — and the position on
every station and in every browser is arithmetic over it, so nothing ticks anywhere.
`play`, `stop`, `locate` and `record` carry `at` the way a Go does. Only the leader
*fires*; the pass itself runs everywhere, because the record of what has been fired has
to stay in step or a promoted follower would re-fire the first half of the song.

**A track is a `Driving` layer backed by an asset.** `pult_render::track` is the codec:
hand-written little-endian, magic `PLTK`, a version, per `(fixture, key)` a list of
change points. Written and read by the crate that is compiled twice, so the browser
hands the bytes to the wasm and there is one parser — a recording is the largest thing
that has ever driven a parameter and two readers of it would drift exactly where it is
longest. Replay is **stepwise**: the recorder wrote a point when the value changed, so
holding the latest one reproduces what came down the wire, and interpolating would
invent motion nobody sent. Stack order is programmer > track > effect > fade > home.

### Six traps, each of which was a defect first

**A deadline says when to wake, not what to do.** The first timeline pass was gated on
its own next deadline having arrived, and it never fired anything: by the time the
engine woke at the deadline the playhead was *past* the event, `next_event_after`
answered `None`, and the pass returned early having skipped the very event it had been
woken for. The deadline belongs in `next_wake` and the pass decides what has been
crossed. A running timeline with no events left costs nothing either way, because
nothing schedules a wake for it.

**Telling a jump from progress cannot be done with a tolerance.** A locate has to take
the tracked state — the latest event per sequence — and ordinary progress has to fire
what it crossed, and the first attempt compared the playhead against where it "should"
have got to by now. That needs a tolerance, and a tolerance on a station that was busy
is a Go that silently did not happen. What works is exact: ask the *new* transport where
the playhead was at the *previous* pass's moment, and if that is not where the previous
pass saw it, somebody moved it. Ordinary progress leaves the transport alone and the two
agree to the millisecond.

**Resuming in place must not re-take the tracked state.** The version before that rule
treated every play as a fresh start, so stopping in the middle of a song and pressing
play again re-fired the last event before the playhead — which for a `GoNext` advances a
cue nobody asked for. A test said so before a rig did.

**`SO_REUSEADDR` on a fixed port is the whole difference from an output.** Every output
socket leaves by an ephemeral port and nothing else wants it. An input has to sit on
5568 or 6454 — the port the protocol names — beside whatever else on the machine is
listening to the same show LAN, and beside a second input of this console's own. Bound
to `0.0.0.0` rather than to the named interface even when one is named, because a
multicast group is joined *on* an interface as a separate act and binding a receiver to
a unicast address is what stops broadcast Art-Net arriving at all.

**A test that clears the programmer clears the wire.** The first integration test wrote
a value into the programmer, cleared it, and grabbed — and got zero, correctly, because
the output it was reading back was rendering the cleared programmer. What holds a value
on the wire without anything being programmed is the fixture's own `home_values`, and
`191/255` is exact in an `f32`, so the assertion is an equality rather than a guess
about rounding.

**A borrow across a write, twice.** `reconcile_recording` held an iterator over
`self.timelines` while deciding to write; the fix is to resolve the pair of ids first.
And the wasm evaluator's frame had to lift `packed` out with `mem::take`, because
composing a track reads the whole evaluator and a mutable slice of one of its fields
cannot be held across that.

### What is not done

**None of it has been pointed at another console.** The loopback test is this station
sending sACN into its own listener, which exercises the parser, the merge, the decoder
and the RPC — and says nothing about what a grandMA or an Avolites actually puts on a
wire. Two sources merging, and Art-Net from a real node, are a venue afternoon.

**A cross-station grab is refused by name.** The page has to be on the station holding
the socket. Asking the station that is would mean putting a universe across the link
carrying the show for a button press; what is missing is the panel saying which console
to open, which it can work out from the row.

**A take is written whole at the end.** A recording is held in memory until the timeline
stops, so a console that dies mid-song loses the take. Streaming it to the asset store
as it goes is possible and was not done: an asset is content-addressed and a partial one
has no sha yet.

**Releasing into a fade still in flight is an approximation.** When a track stops, the
key goes home over `home_fade_ms` to the stack beneath **evaluated at the moment the
release lands** — the model has one fade per key and there is no way to join one that is
still moving. The parameter therefore arrives where playback would have had it and does
not then carry on moving with it. A key with an effect underneath is left alone
entirely, since an effect beats a fade and a release fade under one would be invisible.

```
cargo test -p pult-render track                      # the codec, and what it refuses
cargo test -p pult-render color                      # mix and unmix, both ways
cargo test -p pult-backend --lib connectors::dmx     # render, decode, render again
cargo test -p pult-backend --lib connectors::input   # the merge, and what times out
cargo test -p pult-backend --lib model::timelines    # crossing, jumping, stopping
cargo test -p pult-backend --test timecode           # a wire read back, and a cue that went
cd frontend && npx vitest run src/lib/evaluator.test.ts   # a track, played in the page
```


### 67. A song the console can hear

The audio half of `timecode-workflow`, and the whole of what was left: playing a
timeline's file, drawing it, finding the beats in it, and chasing somebody else's
clock. Task 66 built the position and everything written against it; this is the sound
that position is usually about.

**What went in.** A new pure crate `pult-audio` — waveform peaks with a codec, an LTC
encoder and decoder, the Beat This! detector through `rten`, the chase discipline, and
the two resamplers the other four need. On the station: an `AudioManager` beside the
output and input ones, `cpal` for the devices and `symphonia` for the files, an
`[audio]` section in `preferences.toml`, three RPCs, a LOCAL `audio_status` path, and
the speed-master step in the leader's timeline pass. In the browser: the waveform, and
the pickers around it. `Timeline` gained `peaks` and `detected`, both `Option`, so
`SCHEMA_GENERATION` stayed at 5 — an added `Option` field is what the additive pass is
for.

**The audio callback's sample clock is the reference.** This is the decision everything
else follows from. One station plays — `Timeline::node_id`, or the leader, the rule
`OutputConfig::runs_on` already follows for Art-Net — and it measures the playhead off
the frames its own callback has delivered rather than off a wall clock. A sound card's
crystal and a computer's are two different crystals, and the one the audience can hear
is the one that has to be right. When the two differ by more than 20 ms the station
rewrites the SYNCED anchor, and every other station and every browser follows the
loudspeakers. **A tablet plays nothing**: Web Audio was declined in the grill, because
the reference clock must not be a tab a browser can throttle to one frame a minute when
somebody switches to their email.

**And the 20 ms rule is what makes that safe.** The anchor is the *show's* — SYNCED, on
the link, evaluated by every browser — so a station that rewrote it every buffer would
put a few hundred bytes and a few milliseconds of jitter on the network forty times a
second for a correction nobody can perceive, and the browsers' playheads would visibly
stutter. Twenty milliseconds is `pult_schema::clock`'s own figure, taken deliberately
rather than by coincidence, and `pult_audio::lock` chases to the same one.

**The playhead is the callback's cursor minus the device's own latency**, and the
subtraction is not a detail. A callback that has just filled a buffer has read ahead of
what anybody in the room can hear; a console that anchored the show to the *read*
position would run every cue a buffer early, which at a conservative 512 frames and
44.1 kHz is 12 ms and on a machine set up for safety rather than latency is five times
that. `cpal` reports it as the gap between the callback's own timestamp and the
predicted playback one, and it is stored by the callback because only the callback is
told.

**Audio never gates the transport.** A timeline with no audio, or one on a station with
no device, runs exactly as task 66 left it — everything here is a correction *applied
to* a transport that already works, which is what makes "the sound card is missing" a
status row rather than a show that will not start. `a_timeline_with_no_sound_runs_the_way_it_always_did`
is the gate, and it also asserts that such a timeline reports *nothing* rather than an
empty row: a panel full of "no" is worse than a panel with nothing in it.

**Peaks are an asset, not a derivation.** The station that plays a file reduces it once
— min and max per bin, a hundred bins a second, `i16` — and stores the reduction under
`application/vnd.pult.peaks`; `Timeline::peaks` is that sha. Min and max rather than an
average because a waveform is read as an *envelope*, and a snare that peaks for two
milliseconds is invisible in its bin's mean. `i16` rather than `f32` because the
sixteenth bit of a column's height is not a thing anybody can see and it halves what the
tablet at the back of the room downloads. Computed by the *playing* station, which is
what stops two of them reducing the same file and racing to write the row. A field
rather than a name derived from the audio's sha, because that would be a second
content-addressing scheme and a tablet would be asking for a sha that might not exist
yet.

**The detector is Beat This!, vendored, with its models embedded.** The survey that
chose it was recorded in the entry and has not changed: aubio GPL-3, BTrack GPL-3,
Essentia AGPL-3, MiniBPM GPL-2 or paid, the QM Vamp plugins GPL-2, madmom and librosa
Python. Beat This! (CPJKU, ISMIR 2024) is MIT for code *and* weights, beats madmom in
its own paper, and gives downbeats as well as beats — which is what a speed master
wants, since a detector that only found the pulse would leave somebody tapping for the
bar line anyway.

Three things about it differ from what the entry assumed, and all three are simpler:

- **The `beat-this` crate is vendored rather than depended on**, because its `clap`,
  `glob`, `hound`, `rubato` and `symphonia`-with-every-codec are not optional
  dependencies and there is no feature that turns a CLI's argument parser off. About
  four hundred lines of inference path — the mel front end, the chunking, the peak
  picking — with attribution in the module header and the MIT license beside the models.
- **No `rten-convert`, and so no Python in this repository's build.** `rten` 0.26 loads
  `.onnx` directly (`Model::load_static_slice`), so the files checked in are byte for
  byte the ones upstream published — which is the whole reason the sha256 in
  `models/README.md` means anything. A converted `.rten` would have been a fourth
  artifact nobody could check against anything.
- **The FFT the entry expected is there and is not a direct dependency.** The log-mel is
  an ONNX model rather than arithmetic written here — which is what guarantees the
  spectrogram this console computes is the one the network was trained against — so the
  STFT is an operator inside `rten`'s `fft` feature and `pult-audio` needs no `realfft`
  beside it.

The small model (10 MB) and the mel front end (270 KB) are **embedded**, because a
console at a venue has no internet and a feature that only works on the office wifi is
a feature nobody trusts. The full model is 83 MB — more than the rest of the binary —
and `timeline.model { full: true }` fetches it into the config directory, verified
against `pult_audio::beats::FULL_MODEL_SHA256` before a byte is written, because what
those bytes are fed to is a parser.

**The detector proposes and the operator confirms.** What comes back is written to
`Timeline::detected` and drawn over the waveform in its own color; *Use this grid* is
the write to `grid`. A console that silently rewrote the grid of a show somebody had
already programmed against would be worse than one that could not detect anything.

**LTC is declared, never sniffed, and the chase has three answers.** What the wire
carries is a frame *count*; whether thirty of them is a second is not in the signal at
all, and 29.97 non-drop against 30 is one frame in a thousand — right all afternoon and
wrong at the performance. So the rate comes off the timeline. `pult_audio::lock::chase`
answers `Hold` under 20 ms, `Varispeed` within ±2% up to a second, and `Locate` beyond
it: ±2% is about a third of a semitone, past which a resampled stem is audibly wrong,
and it is also what bounds the correction in time — at 2%, twenty milliseconds closes in
one second. **The anchor is written from the timecode's position and never from our own
playhead**, because the generator is the authority and our sound is the thing being
corrected. **Lock loss stops nothing**: the timeline runs on from the last anchor and
the status says "LTC lost" until frames return, since a dropout mid-act is not a reason
for the show to stop.

**And chasing does not press Play.** Whether a timeline is running stays the operator's;
this steers a running one. A console that started the act because a machine down the
corridor began rolling would be a surprise nobody asked for.

**A timeline drives a speed master as a bounded step.** Crossing a grid segment writes
that master's `bpm` and its `t0` — the wall millisecond the segment's downbeat fell at,
worked out backwards from the anchor so a late pass still puts the "one" where it
belonged. One write per segment and none in between, which is `types::speedmaster`'s own
discipline: the new rate and the anchor it is measured from arrive together, so a tempo
change is a step in phase rather than a drift. A locate restates it, because the
playhead has moved to a different bar; **stopping does not**, so the chases go on running
at the song's tempo through the applause.

### Eight traps, and one measurement that changed a decision

**A slow DC tracker cannot decode a quiet feed.** The LTC decoder finds its crossings
against a running mean, and the first version averaged over a second — which is right
for following an offset and wrong for everything else. A signal at 5% riding a 0.4 DC
offset never crossed at all inside a buffer shorter than the averaging window, because
the *excursion* the hysteresis band is a fraction of had latched onto the offset rather
than onto the signal. Twenty milliseconds is where the two pressures balance: the
slowest thing LTC puts on a wire is half the bit rate, 960 Hz at 24 fps, so a 50 Hz
tracker follows an offset and cannot follow the code. A test at four gains and two
offsets is the gate.

**Sixty-three seconds against 0.44.** The detector's own test took **63 s** in a debug
build and **0.44 s** at `--release`, on the same machine and the same thirty seconds of
audio. That is not a slow debug build; it is a SIMD matrix kernel compiled as scalar
Rust. The cheap answer was `[profile.dev.package.rten*] opt-level = 3` in the workspace
manifest, which brings it to **1.09 s** — and the consequence is not only a test that
can stay in the ordinary suite rather than being an `#[ignore]` nobody runs, but a
*console* that can detect beats in a development build without somebody deciding the
feature is broken. Nothing else in the workspace is opted in: this is the one dependency
whose unoptimized form is unusable rather than merely slower.

**Telling this station's own anchor write from an operator locating needs the exact
comparison, again.** The manager rewrites the anchor and then sees its own write come
back through the engine; an operator locating looks identical from one row. The answer
is `model/timelines.rs`'s: remember the transport as it stood, and the transport this
station last *wrote*, and compare exactly. A tolerance would either miss a small locate
or leave the station chasing its own echo for ever.

**A `cpal::Stream` is not `Send`, and enumeration blocks.** Either would force a thread;
together they decide the shape of `infra/audio/device.rs`. The stream lives on a thread
that outlives the call which built it and answers over a `tokio::sync::oneshot` — whose
`send` is synchronous, which is what lets a std thread hand a result back to an async
caller without a second channel. And every enumeration goes through `spawn_blocking`,
for the reason `infra/stations` puts the disks on a probe thread: a six-second call on
the runtime is a station that accepts no connection.

**The RPC prefix table is a gate and it caught this.** `audio.` and `timeline.` had to
be added to `is_local_rpc`, and `the_table_and_the_dispatcher_agree` failed until they
were — which is the test doing exactly what it was written for. `timeline.` singular
does not collide with the `timelines` collection: an entity command is a *path* write and
never reaches that function.

**A tempo taken from one interval is 2.4 bpm wrong, and only a real song showed it.**
The detector works at 50 frames a second, so every beat it reports is quantized to
20 ms — and at 128 bpm a 468.75 ms beat lands on 460 or 480, whose median is 460, which
reads as **130.4 bpm**. Over a minute that walks a whole bar out of step, and none of the
hand-written corpora could see it because they were all built on exact intervals. The
fix is two things: the tempo comes from the **span** of a stretch rather than from one
interval, and the number of beats in that span is the *count of intervals* rather than
`span / median` — dividing by a biased median invents two extra beats and gets 130 back
again, which is how the first attempt at the fix failed. There is a corpus case built out
of deliberately quantized beats now, and it asserts the naive reading is wrong before it
asserts the real one is right.

**The same file put back was never reduced again.** `reducing` is keyed by the audio's
sha and stops two passes starting at once; leaving a sha in it after the write meant that
replacing a timeline's audio with the *same file* — which clears `peaks` — left the panel
saying "the station is still reducing this file" for the rest of the show. What stops the
work being repeated is `Timeline::peaks` being set, and the set only ever guarded the
*start*. A file that will not decode is remembered separately, in `refused`, which is the
one thing that should be. Found by driving the panel with a browser and reading the row
back out of the showfile, which is also how the tempo defect surfaced.

**A generated stream's first frame is partial.** The integration test fed one second of
LTC and got no lock, correctly: a decoder that has just been switched on starts mid-bit,
so the first sync word it finds has a fragment in front of it and is discarded rather
than decoded as a mixture of two frames. Feeding two seconds is the fix, and the rule it
enforces — *a short frame after a good one is dropped* — is what stops a dropout being
reported as a position.

### What is not done

**None of it has been pointed at a real generator.** The corpus is this console's own
encoder feeding its own decoder, at every rate and four sample rates, upside down and
quietly — which exercises the biphase decoding, the frame layout and the drop-frame
arithmetic, and says nothing about what a Rosendahl or an ATEM actually puts on a
cable. A venue afternoon, like the DMX input half before it.

**No test opens an audio device**, and CI has none. The seam is
`AudioHandle::feed_timecode`, which pushes samples into exactly the queue a `cpal` input
thread pushes them into — so the decoder, the chase, the anchor write and the firing are
all real and only the cable is not. What is therefore untested is `device.rs` itself:
the sample-format conversions, the latency reading, and what happens when a device is
unplugged mid-show.

**The waveform is drawn and the peaks are not resolved further than 10 ms.** A hundred
bins a second is finer than any zoom the panel offers, but somebody editing a take
against a transient will eventually want sample-accurate zoom, and that is a second
resolution rather than a change to this one.

**A debug link on macOS now warns that `__eh_frame` is over 16 MB**, which is the
inference runtime's code and not the embedded model. The release build links clean, and
so does CI. It is a note about the compactness of unwind tables and not about
correctness.

```
cargo test -p pult-audio                             # peaks, LTC, the detector, the chase
cargo test -p pult-backend --lib infra::audio        # who plays, and the two conversions
cargo test -p pult-backend --lib model::timelines    # the speed-master step
cargo test -p pult-backend --test audio              # timecode in, an anchor and a Go out
cd frontend && npx vitest run src/lib/waveform.test.ts
```

### 68. The loop every other desk has

`programming-workflow`, built 2026-09-09 in six packages with a commit each. It was
the first entry in *What is next* about the console being **used** rather than about
what it can reach: the loop select → set → store → play → update had no whole here, a
cue's contents were visible nowhere, and there were no presets at all.

**What went in.** A `Dialog` primitive and a full-screen Setup mode; a fixture sheet
that colors every cell by where its value came from; a cue sheet that is the editor
of one sequence; Store, Update and Clear as verbs in the top bar with a keymap;
track/cue only; and presets, which are the only schema change. `SCHEMA_GENERATION`
stays 5 — a new table and a `#[serde(default)]` key inside a JSON column are "a field
added", the path `effect` and `easing` took.

**A color says where a value came from, and this console does not have to store it.**
Every other desk puts a flag on a value to color one. The model here already keeps
what is *driving* each parameter, so `lib/sheet.ts`'s `source(drivenBy, track,
shownCue)` reads the answer off `driving.ts`'s four layers and the panel calls that
rule rather than restating it. Programmer amber, recording green, effect magenta,
this cue white, tracked cyan, home gray — MA-near deliberately, because an operator
who has stood behind a grandMA reads amber as the programmer without being told.

**Looking at a cue is not taking it.** A click on a cue row sets `cueInView` and the
fixture sheet draws the stack *up to* that cue — hard against tracked, with the number
of the cue a tracked value came from — reaching no output at all. A double-click, or
the Go column, takes. Clicking a cue to see what is in it is the commonest thing
anybody does with a cue list, and on a desk where that took the cue it would be the
commonest way to put the wrong look on stage.

**"A cue is the stack up to it" is now evaluated twice.** `trackedThrough` in
`frontend/src/lib/cues.ts` mirrors `cue::tracked_through`, because a cue clicked in a
list has to color the sheet in the same frame and a round trip inside that is a sheet
that flickers. `testdata/tracking.json` holds the two together and is read by
`cues.test.ts` and by `crates/pult-schema/tests/tracking_corpus.rs` — the arrangement
`selection-queries.json` and `transforms.json` already have.

**Update needs no target, and that is why it is one press.** `updateDriven` writes each
held value into the cue driving it *now*, one gesture over however many cues it touches.
Keys nothing is driving are the honest exception and are handed back rather than guessed
at: the Store dialog opens with exactly those ticked.

*How* it knows is `drivingCues`, and the entry was wrong about it — see the traps.

**An edit to a cue that is standing moves the rig**, which is the other half of Update
meaning anything: change the value, press Update, and the stage keeps looking the way
you set it rather than snapping back to what the cue said a moment ago. One rule covers
that and a palette edit, because they are one thing —
`Playback::repoint_edited_captures` restarts every standing fade whose capture no longer
agrees with where the fade is going.

**Cue only writes what the next cue was tracking into it.** For every key the store
changes that the next cue does not capture itself, so the change stops at this cue's
edge. The compensating capture carries the value and **none of the timing**: it is
going into a different cue and should move the way that cue moves. Store and
compensation are one gesture, so cue only is one Ctrl-Z.

**Presets are a reference first and a literal beside it.** A capture that names a
preset also keeps `value`, the copy taken when it was stored, and that copy is *never*
rewritten by a preset edit — it is a record of what the cue was stored as, not a cache
of what the preset now says. So **deleting a preset cascades nothing**: every cue that
used it goes on running exactly as it did, the UI says "preset missing", and Ctrl-Z of
the delete restores every link because no link was ever broken.
`ParameterCapture::value_in` is the one resolution, called by `start_capture`, by the
playback pass and by `paperwork.cueValues`.

**And editing one reaches the cues that are standing.** Which is the whole reason a
palette is worth having: change *warm* and the look on stage changes, rather than
changing the next time somebody takes the cue. `"presets"` joins `PLAYBACK_COLLECTIONS`,
and `repoint_edited_captures` — the same function Update leans on — restarts the fade
from `value_at(now)` over `home_fade_ms`. The pattern `release_key` follows, and for the
same reason: swapping a running fade's `to` in place would jump, because `from` is where
it started and the eased position between them would move. The home fade is the duration
on purpose: the capture's own time is how long *taking the cue* takes, and this is a
value moving under one. Gated on a counter over `cues` and `presets`, so a pass woken by
a fader never walks the fades.

**A preset is any mix, and its group tags are derived.** One flat pool whose values may
be a position and a color together, because that is what a look is; the I/P/C/B/O tags
an operator filters by come from the keys and are never stored, so a preset that grows a
color is a color preset from that moment and nobody has to reclassify anything.

**Moving a value breaks the link, in one write.** A fader, a typed number, an `at +10`
— each writes the whole programmer row with `preset: null` rather than a value and a
clearing write, because two writes leave a moment in which the show says the parameter
is still that palette's while holding a number the palette does not say.

**Setup is a mode.** `PanelMeta.home` is `workspace | setup | both`: patching, fixture
types, devices, I/O, network, session, plugins, MVR-xchange, the show and the settings
are errands, and an errand that costs a tile costs the picture somebody is programming
against. Each section is the panel component **unchanged**, which is the whole trick
and why it was cheap. What stayed a panel stayed for a reason already written beside it
— a sparkline is only a record because the panel witnessed it, a log subscribes while
it is mounted, a wire view *is* an `output.watch`. The fixture type editor left the
Patch panel, where it had been taking the top third of the one panel somebody actually
patches in, and the `setup` layout preset went with it.

**Space is Go on the cue sheet touched last, and with none focused there is no Go.**
A console with three cue sheets open has to answer which one Space means; last-touched
is the answer an operator already has in their head, and answering it by picking one
would be a look on stage nobody asked for. So: a toast.

#### Traps, each of which was a defect first

**A recording is the one layer a page cannot read off a fixture row.** A fade and an
effect are `live_fades` and `live_effects`; a take is bytes that never leave the wasm.
So `Evaluator::recording(now_ms)` answers which watched keys a rolling take is
asserting — a *read* over `TrackAt::value_at`, which `composed` already uses, so there
is no second answer to when a recording is speaking. Two things it had to get right:
**a track says nothing before its first point**, so a key a rolling take merely carries
is not one it is asserting; and it is asked only while a timeline is running, so a
settled console never crosses the boundary for it. The entry said "no evaluator
change", and without this the green in its own decision table could never appear.

**`values` is a SQL keyword.** `Preset::values` made the generated DDL a syntax error
and every demo failed to seed. Fixed as the *class* rather than by renaming the field:
identifiers are quoted in the macro's `column_defs`, in `db.rs`'s select, upsert and
delete, and in both migration passes — which have to unquote before comparing against
what `PRAGMA table_info` reports. The next `order`, `group` or `index` somebody names
would have failed the same way, at the moment a show was first opened.

**The command-line plugin had not compiled since fade curves landed.** The entry called
its `easing: Linear` "one small bug on the way"; in fact its `Cue` literal was also
missing `easing`, so `scripts/build-plugins.sh` had been failing and the tests were
running a stale checked-in component — which is why one of them asserted `"Linear"` and
passed. **A checked-in build artifact hides a build failure**, and nothing in the suite
said so. Both are fixed and the assertion now says `null`.

**A guest could not spell a parameter key.** Reading which cue drives a parameter means
opening `live_fades`, and `parameter_key`'s own doc says three places derive it. So
`pult-codegen` mirrors that one function into the SDK by an explicit list — the mirror
carries shapes and not code, and this is the stated exception — and always carries
`EffectSource`, which reachability could not see because it is reached only through
`RunningEffect`. A fourth hand-written spelling would have been a plugin reading a key
nothing writes.

**A gesture across three rows is three oplog entries and one undo.** The oplog folds
repeats of *one path* inside a gesture and cannot fold writes to different rows, so the
counts gate asserts the property that actually matters — one gesture id across every
write, and one undo putting all three cues back — rather than one history row, which
was the entry's wording and is true only of a drag.

**The theater demo has no movers.** Profiles, fresnels and a cyc batten: there is no
pan or tilt in it, so the entry's "two positions and three colors" could not be
seeded. It gets three cyc colors and two front-wash states, which is what "any mix"
means — an intensity look is as much a preset as a color.

**Update cannot read `live_fades`, and the entry said it could.** "Writes each key into
the cue driving it now (`live_fades[key].cue_id`, `live_effects[key].source`)" is exactly
backwards: `emit_motion` skips every fade and effect under a key the programmer holds —
deliberately, since the programmer wins and a description nobody would evaluate is noise
on the link — so at the moment Update needs the answer, the row is gone. Every press said
"nothing here is being driven by a cue". The answer is the **latest capture of the key
over the tracked stack of each live sequence**, with the sequence that went most recently
winning a contested one, because that is what `start_capture` did to the parameter.
`drivingCues` in `cues.ts` and the same walk in the plugin; `trackedThrough` again rather
than a third rule.

**And a cue captures the same key for every fixture in it.** The first
`repoint_edited_captures` indexed a cue's captures by parameter alone, which collapsed a
whole system into whichever lamp came last — and then restarted twenty fades to a value
that was not theirs. Every unit test had one fixture in it and passed;
`scripts/demo.sh --demo theater` moved the whole Back wash on one color edit. The index
is keyed by cue, fixture *and* key, and there is now a test with two fixtures on one key.

**And an editable panel in Setup had no way to unlock.** The Edit toggle lives in the
tile chrome — deliberately, so it is the same control in the same place on every panel
that has one — and the Setup dialog is chrome that forgot it. Patch, Devices and Network
could still be unlocked from a tile, since the toggle is one store per panel id; Plugins
and Settings live only in Setup and were locked for good. Setup carries the toggle now,
beside its title, where a tile puts it beside the tab strip.

Worth keeping the shape of those: **the by-hand gate found three defects the suite could
not**, two of them about several of a thing where a test had one, and the third about a
control that only exists in a place no test renders.

#### What is not done

- **Reordering a top-level collection.** A pool is in creation order plus the group
  filter. Sorting one wants a `["presets", "__reorder"]` verb with `WriteJob::Order`
  and undo, and that is the first of its kind: it wants to be general over every
  collection rather than a preset feature, and `order::save` rewrites a whole
  collection. Recorded here rather than done, which was the entry's own recommendation
  and is the decision.
- **Global (type-wide) presets.** "Every Mac Aura's warm" needs a rule for a fixture
  the preset has never seen, and inventing one in the dark is how a palette starts
  asserting things nobody set.
- **Preset plus offset** — a position palette with a per-fixture nudge on top.
- **Blind, highlight and fan**, which stay in `3d-programmer-remainder`.
- **Mark / MIB**: moving a head to its next position while it is dark.
- **An effect pool.** Effects are held in the programmer and stored into cues; a pool
  of them is a second entity and a second recall rule.

```
cd frontend && npm test                    # the sheet's colors, tracking, cue only, presets
cargo test -p pult-schema preset           # value_in three ways, and an older capture
cargo test -p pult-schema --test tracking_corpus   # the other half of the corpus
cargo test -p pult-backend --lib playback::tests   # a standing cue follows an edit, and only it
cargo test -p pult-backend --lib demo      # and the same against the theater demo
cargo test -p pult-backend --test counts   # a store across three cues is one undo
scripts/demo.sh --demo theater             # and by hand, against the gates in the entry
```


### 69. A flow that remembers

`flow-state`, built 2026-10-19 for the first gig the console runs: a haunt maze where
an area has a PIR at each door, its scare must not fire again while somebody is
inside, and a light at the entrance goes green when the second area is empty. The
rule the gig set is that none of that is in code. Occupancy, lockout and the traffic
light are show data built out of four general parts, and the flows test suite builds
both of them from those parts alone.

**What went in.** A `variables` collection; a flow source that reads a variable and an
action that changes one; a `Gate` node; flow actions that play and stop a timeline; a
timeline `end` that stops or loops; four `variable.*` station RPCs; and a Variables
panel. `SCHEMA_GENERATION` stays 5. The new table is free, and `Timeline::end` is one
`Option` column with `#[serde(default)]`, so an existing show opens with every
timeline running on as before.

**The definition is the show's and the value is the session's.** Name, kind, initial
value and bounds are PERSISTED. The value is SYNCED, so a hot spare that takes over
knows whether area 2 is occupied, and it is an `Option` where `None` *is* the initial
value. A SYNCED field is never read back from a showfile, so opening a show starts
every variable at its initial value with no reset code at all.

**A value is written unattributed, by everybody.** A PIR edge was already an oplog line,
because a sensed value is a SYNCED write, but it was never a History row:
`recent_by_people` filters on `user_id`. A flow's variable write is the same kind of
line. A phone's write has to be too, or a reset would be a row in the History panel
and something for Ctrl-Z. A field write and an entity command both carry the caller,
so the values go through `variable.set`, `variable.add`, `variable.toggle` and
`variable.reset`, resolved in the actor the way `__by` is, so that two PIRs counting
in the same millisecond both count. `a_pir_counting_into_a_variable_writes_no_history`
in the counts test is the gate.

**A change is found by comparing, not by being told.** `Flows` keeps what each variable
held at the end of the last tick and diffs the graph against it. So a flow's write, a
phone's and a peer's all reach a `Read` node by the same path. A variable seen for the
first time is recorded and not fired, which is the rule a button already followed and
for the same reason: a station promoted mid-show meets every variable at once.

**A level now decides whether a pulse goes through.** `Gate` takes a pulse on port 0 and
a level on port 1. The alternative was already drawable, two levels into an `And` and
an edge after it, and it is wrong in a way that matters in a maze: the count dropping
to zero while the entry PIR is still warm *is* a rising edge of the `And`, and that is
a scare nobody walked into. `an_area_freed_while_its_pir_is_still_warm_does_not_scare_anybody`
is that case.

**The cycle rule task 12 left open, answered.** Nothing a flow writes is visible inside
the pass that wrote it: actions are effects the engine applies afterwards, and a gate
reads the value from before the pulse. That is what makes "PIR → only if *free* →
scare" beside "PIR → *inside* + 1" fire the scare once and then lock it out, with no
ordering between the two branches to get right. The write is seen on the next pass. A
run of passes that react only to the previous pass's variable writes is cut at
`MAX_CHAIN` (16), with a `warn`. Feedback that settles (a count clamped at a bound
stops writing) is never cut; an oscillator stops and says which variables it was
spinning.

**A scare has to finish.** A flow told to ignore a running timeline would otherwise
ignore it all night, because a timeline ran for ever. `Timeline::end` is a position and
`Stop` or `Loop`. The leader acts on it the way it acts on an event, as the timeline's
own `stop` or `play { fromMs: 0 }`, anchored on the wall millisecond the end fell at, so
a loop does not drift by a pass's lateness each time round. The end is a deadline in
`next_deadline`, nothing past it is crossed, and an end at zero is no end, because a
loop there would start again on every pass.

**SetParameter against a running fade was already answered.** The editor's note said a
fade wins; `Playback::set_parameter` says the last writer wins in both directions. The
note now says that. The action also learned to pick a
parameter and a value, which the editor never offered: it set whatever the
fixture's first parameter defaulted to, so a traffic light could not be built at all.

#### Traps

- **The routing list.** A new RPC prefix has to be in `is_local_rpc` as well as in
  `LOCAL_RPCS`, or the WebSocket sends it to the entity dispatcher.
  `the_table_and_the_dispatcher_agree` caught it.
- **A new collection's table comes from codegen.** `001_initial.sql` is generated, so a
  collection that exists in the schema and not in that file is "no such table" on the
  first create. Run `pult-codegen` before the first test that writes one.
- **Jump detection reads the raw playhead.** Clamping the stored position to the end
  made the pass after the end look like a locate, and fire the tracked state.
  `Seen::position_ms` keeps the unclamped figure; only what is crossed is clamped.

#### What is not done

- **Loop and audio.** A looping timeline with audio relies on the playing station
  following the anchor a `play` writes. That is the next item's to confirm: audio clips
  with their own loop flag and routing.
- **A text variable.** Flags and numbers only. "Which act is on" is a number and a label
  until something wants text.
- **A changes-between-ticks history.** A variable set to 1 and back to 0 between two
  flow passes is seen as no change. A PIR's own edges are not affected (they arrive as
  events), only a value written and unwritten faster than the engine looks.

```
cargo test -p pult-schema variable                    # ops, bounds, a flag
cargo test -p pult-backend --lib model::flows         # occupancy, the light, the gate, the chain
cargo test -p pult-backend --lib model::timelines     # an end, a loop, a deadline
cargo test -p pult-backend --test counts              # a night of PIRs is no History
cd frontend && npx vitest run src/lib/flow.test.ts
```

### 70. A scream in one zone, and a bed in two others

`audio-clips-and-routing`, built 2026-10-20 for the same gig as task 69. A haunt plays
out of Dante Virtual Soundcard with more than eight zones: a scream in the speaker of
the area it is for, the ambience in the others, and a scare that is a scream *and* a
bang. A timeline had one file and played it to every channel of one device.

**What went in.** `Timeline::audio` and `peaks` became `clips: Vec<AudioClip>`. A clip is
an asset, a start on the timeline, a trim (`offset_ms` into the file and `length_ms` of
it), gain in dB, fades, a loop flag, its own `peaks`, and a `destination`. A stored shape
changed, so `SCHEMA_GENERATION` is 6 and a generation-5 show is refused by name rather
than opened with its audio silently gone. Also new: `pult_audio::mix`, the arithmetic of
all of it; the LOCAL `audio_output` path; `clip_faults` on each timeline's status row; a
`clipId` on `timeline.detect`; and clips as blocks on lanes in the waveform, dragged to
move and trimmed at their edges.

**A destination is per clip, and an enum.** `AudioDestination::Station { channels }`
names output channels counting from one, the way a patch bay and Dante Controller do.
Item 4 of the gig adds `Node { … }`, which a node plays from its own flash or from a
stream. Per clip rather than per timeline because one scare plays out of the zone
speaker and a prop at once.

**Three routing rules, and a refusal.** A mono file goes to every channel it names. A
file with as many channels as it names, or a multiple, goes across them in order, so
stereo to `[5, 6]` is left on 5 and right on 6. Anything else is the downmix on each
channel, because stereo to one zone speaker should be the whole song and not its left
side. A channel the device has not got refuses *that clip*, by name, on the status row,
and the rest of the timeline goes on sounding. It is never folded onto a channel the
device has, because that is somebody else's speaker and nobody at the desk can tell it
from silence.

**One stream, a deck per timeline.** Each timeline used to open its own `cpal` stream.
CoreAudio would mix two of them on one device, but two callbacks are two clocks. Now
every running timeline a station plays is a *deck* in one mixer inside one callback, at
the device's full channel count. Each deck has its own cursor, advanced from the same
sample count. So **each timeline anchors itself**, as task 67 had it, and two timelines on
one station cannot drift apart. The drift rule is unchanged: measured off the deck's
cursor minus the device latency, rewritten past 20 ms. It is now measured only while
something on the deck is audible, for the reason a finished file was not measured
before.

**The callback neither locks nor allocates nor frees.** Decks arrive over a bounded
`crossbeam_queue::ArrayQueue`, built off the audio thread. What a deck replaces goes
back over a second queue and is dropped by the manager on its 25 ms tick: a deck holds
`Arc`s to decoded files, and releasing forty megabytes of samples between two buffers is
a click. An edit to a running timeline (a clip dragged) builds a new deck that carries
on from the old one's cursor rather than from where the manager last thought it was.

**The device stays open while anything here has a clip, running or not**, and every
clip's file is decoded as soon as it is on a timeline. A scare is a timeline a flow
starts, and opening CoreAudio or decoding an mp3 takes longer than a scare may take to
begin. Closed when nothing this station plays has a clip, so a console with no sound in
its show holds no device.

**A loop at the timeline's end follows the anchor, and does not wait for it.** The deck
knows the end and wraps there itself, sample-accurately, or holds there silent at a
stopping one. When the leader's relocate arrives it lands where the sound already is,
so a foreign transport change is followed only if it is more than 20 ms from where the
sound is. Otherwise each lap would be a seek and a click. Drift is measured against the
transport *folded* the same way, or the moment between the deck wrapping and the
relocate arriving reads as a whole lap of drift. Watched on a live station: an ambience
looping at 16 s held 8–11 ms from the anchor across every lap.

**A deck starts a latency ahead.** A deck put in at the show's position is heard a
device latency later, so it starts that far ahead, and so does a seek. Without it, every
play and every locate began 10 ms behind on a laptop and 50 on a machine set up for
safety, which the drift rule then corrected with one needless anchor write.

#### Traps

- **The waveform write was a ping-pong.** `clips` is one column, so writing one clip's
  peaks writes the list. The timelines arriving at the manager are behind its own writes.
  Each stale copy without a waveform started the reduction and the write again, and with
  two files on a timeline they overwrote each other for as long as the station ran. It
  showed as `reduced to a waveform` in the log every second. The manager now remembers
  each file's reduction (`reduced`) and each clip it has written (`peaks_written`).
- **The chase test fails on this machine with or without this task.**
  `a_station_chases_timecode_and_fires_what_it_crosses` fails run alone on 88b13e1 and on
  `aadf237` as well as here, and passes in the full suite. The listener opens the
  machine's real input, and a microphone at another rate resets the decoder. That
  belongs to task 67's open item about `device.rs`, not to this one.
- **A shared target directory with a second worktree went stale.** After building an old
  commit from `/tmp` into the same `target/`, `pult-audio` was not rebuilt and the
  backend could not find `mix`. `touch` fixed it. Compare across commits with the same
  target (memory: like for like), and touch a crate that seems to have forgotten itself.

#### What is not done

- **Node destinations.** The variant is named and the node half (firmware and protocol)
  is written. The console half is item 4.
- **A per-zone level.** A clip has a gain and the zone has none. A Dante zone that wants
  turning down is turned down in Dante Controller or on the amp.
- **Crossfaded loop seams.** A repeated region wraps hard (since task 91 a clip repeats a
  number of times rather than for ever). An ambient bed made to loop
  loops cleanly, and a region trimmed out of the middle of a song clicks at the seam.
- **A browser on a station that is not the playing one** is offered sixteen channels to
  route to, because `audio_output` is LOCAL and describes the device of the station it
  is connected to.
- **Never run against DVS itself.** Built and watched against a six-channel virtual device
  (NDI Audio). Sixty-four channels at Dante's buffer sizes is what the to-test file asks
  for.

```
cargo test -p pult-audio mix                          # placement, routing, decks, the end
cargo test -p pult-backend --lib infra::audio         # folding, a beat moved through a clip
cd frontend && npx vitest run src/lib/waveform.test.ts
```


### 71. A scream from the skeleton itself

`node-audio`, built 2026-10-20 for the Heinz Horror Garten. Task 70 named
`AudioDestination::Node` and left it empty. The node half was already written: firmware
`7a76c24` and the protocol in `OpenHaunt/node/docs/13-audio.md`. A node keeps WAV
clips by sha256, starts them on named voices at a show time, and takes one L16 RTP
stream at a playout delay the console chooses. This is the console's half.

**What went in.** `AudioDestination::Node { serial, mode }` and `NodeAudioMode` (`Clip`
by default, or `Stream`). `DiscoveredDevice` gains `audio` (read from the `/info` body)
and `audio_status` (from MQTT `audio/status`). The directory entry gains `audio` and
`on_broker`. `node_audio` is a new LOCAL path holding each node's store as the station
driving it sees it. `pult_audio` gains `wav` (PCM16 and IMA ADPCM, written and read),
`rtp` (an L16 packetiser) and `mix::bounce`. `infra/audio/nodes.rs` does the rest. The
simulator gained a loudspeaker (`--audio`, or `audio` in a config file) that keeps what it
was sent, so the console can be tested against it end to end.

**Clip or stream is the operator's choice, per clip, and clip is the default.** It is
not worked out from the file. A clip that grew past the node's store and quietly became
a stream would change its latency and start depending on the wifi, with nothing at the
desk saying so. A clip that does not fit is refused on the clip, by name, as
`does not fit on the node`.

**What a node keeps is the region the timeline plays.** It is trimmed, faded,
resampled and written once (`mix::bounce` and `wav::encode`), so a node looping it
loops exactly what a deck would. Ten seconds or less goes as PCM at the node's rate,
because ADPCM's noise floor is audible under a quiet sting. Anything longer goes as
ADPCM at 32 kHz, which is a quarter of the size. Both encodings are deterministic, so
the sha is the same on every station and after every restart. **Gain travels on
`play`**, not in the file, so a fader dragged in rehearsal does not rewrite flash. A
node cannot amplify, so above 0 dB plays at 0 dB.

**The station driving the nodes is the one that talks to them.** That is the leader:
it holds the broker and publishes `openhaunt/clock`, and every `at` is read against
that clock. `Timeline::node_id` still decides which station mixes the *station* clips,
so a scare with a scream in Dante and a bang on a prop can be played by two machines.

**`at` is the show time this time round of the clip starts**, worked out from the anchor
(`nodes::occurrence`). It is sent at most two seconds ahead, because the protocol does
not say how long a node holds a command. A locate into the middle of a clip sends the
start in the past and no offset, and the node joins where the clip would be by now. A
looping timeline is a new time round per lap. A resend is suppressed within
`DRIFT_MS`, so the leader's relocate at the top of a lap, which lands a millisecond
off, is not a second `play`.

**Uploads are off the loop, one per node, and only once a clip has settled.** A PUT of
megabytes into flash stops the node's caches for every sector erase, and a trim being
dragged is a new file every frame. So `nodes::plan` hands each idle node one request,
in this order: ask what it holds, delete what nothing wants, then upload what has
stood still for `SETTLE_MS`. Delete comes before upload so that yesterday's scream is
not what makes today's not fit.

**A stream is a thread timed from the show clock**, not from a sound card: the node has
its own DAC and plays each sample at the show time the session maps it to. The thread
renders the node's stream clips with the same `Mixer`, puts every deck back at the
transport's position for the next frame whenever the timeline changes, and repeats the
session's `start` every five seconds with the same mapping. That re-anchors nothing,
and a node that rebooted mid-stream picks the session back up. A station that falls
more than 500 ms behind moves the mapping on rather than sending a backlog nobody will
hear.

#### Traps

- **Nothing may be deleted before the timelines arrive.** At start-up nothing is
  wanted yet, so every clip on every node looks unwanted. `plan` deletes only after
  `saw_timelines`.
- **A node on mDNS is not a node on the broker.** Audio has no HTTP form of `play`. A
  node that was resolved but has not connected yet would miss a command that the
  console had marked as sent. `on_broker` went into the directory, and a node becoming
  reachable has its sent voices and its store view forgotten, so everything is sent
  again.
- **A voice name made from the head of two uuids** was `0000000.0000000` for every
  clip in a test, because `Uuid::from_u128` keeps the high bits zero. The tail is just
  as random in a v4, and differs in tests too.
- **The chase test was hermetic only by luck.** A station started in `tests/audio.rs`
  read the real `preferences.toml` and opened the machine's default input. It now names
  devices no machine has, through `PULT_PREFERENCES`. Run alone today it passed both
  with and without that change, so task 70's failure was not reproduced. It is just no
  longer possible.
- **This machine's mDNS does not carry the simulator's announcements**, not even to
  `dns-sd`. The screenshots came from a throwaway harness that starts a station and two
  simulators in one process and resolves them by hand. The e2e tests resolve by hand
  for the same reason, and always have.

#### What is not done

- **Never run against a node.** The firmware it talks to has not met hardware either.
  Every figure here (the 150 ms delay, two seconds of lookahead, the settle time) is a
  default nobody has heard yet.
- **No output choice per clip.** A node has one I2S bus, so every output plays the same
  mix. Enabling one is `audio/output`, and nothing in the console sends it yet.
- **A timeline played at a rate other than 1** has its starts placed correctly, but the
  node plays the clip at normal speed.
- **Holes in the protocol, decided here.** It does not say how far ahead a node will
  hold a `play`, or whether a replacing `play` takes over when it arrives or at its
  `at`. The console sends at most two seconds early and stops a voice that is sounding
  before replaying it later. It does not say which UDP port a stream should use either;
  the console uses 5004 for every node, since each has one stream.

```
cargo test -p pult-audio wav rtp mix                # the files, the packets, the bounce
cargo test -p pult-backend --lib infra::audio       # when, what next, how a voice is named
cargo test -p pult-backend --lib devices::e2e_tests # upload, play, stop, delete, and a stream
cd frontend && npx vitest run src/lib/destination.test.ts
cargo run -p openhaunt-node-sim -- --module contact --serial area2 --audio
```


### 72. A page of big buttons, for the phone at the maze entrance

`surfaces`, built 2026-10-20 for the Heinz Horror Garten. Task 15 left a line that has
been true ever since: *nothing is responsive*. A tree of tiles on a phone is a tree of
very small tiles. A maze runner at the entrance does not want the desk shrunk. They want
one page that says whether area 2 is empty, a button that clears it, whether the light
is green, and the ambience on and off. That page has to be show data, because nothing
about a maze may be written in code. There was no *What is next* entry for it. The one
written for this task had five questions, answered below, and left the list when it was
built.

**What went in.** `Surface { id, name, tiles }` is a PERSISTED collection, and
`SurfaceTile { id, label, color, size, target }` is one JSON column of it, the way
`Layout::tree` is. A `TileTarget` is one of:

- `Heading`;
- `FlowButton { node_id }`;
- `VariableReadout { variable_id, stops }`;
- `VariableSetter { variable_id, op }`;
- `Timeline { timeline_id, from_start }`;
- `SequenceGo` or `SequenceOff { sequence_id }`;
- `Parameter { fixture_id, parameter }`.

`frontend/src/lib/surface.ts` holds everything worked out from those: names, colors,
positions, edits and the link. `SurfaceTiles.svelte` draws them, `SurfacePanel.svelte`
is the editor, and `routes/surface/[[id]]` is the phone. The QR code comes from
`qrcode-generator` (MIT, no dependencies, drawn in the page).

**What a tile can point at is the show's own nouns, and no new acts.** Every press goes
the way the thing's own panel already sends it:

- a flow button through its `press` command;
- a variable through the unattributed `variable.*` RPCs of task 69, so a phone resetting
  an area is not a row in History;
- a timeline or a sequence with the console millisecond it was taken at, refused rather
  than guessed while the page has no clock offset.

A second path for any of them would have been a second set of rules about who wrote
what.

**A heading is a tile.** The surface for one maze has the same readout and the same
reset per area, and six identical tiles in a column cannot be read at a glance.
`Heading` is the cheapest grouping there is: a label across the page, with no nesting
for the editor to manage.

**A readout's color is a list of stops, not a pair.** The highest stop at or below the
value wins, and below every stop the lowest one wins. So a flag is `{0: green, 1: red}`
and a count can be green, amber and red. A count somebody drove to −1 by hand still reads
as "empty" rather than as a tile with no state. With no stops, a flag is the tile's color
when on and gray when off. **A relay that is on is drawn in the tile's own color**: the
first screenshot had the traffic light's red relay as a green tile reading "on", which is
exactly backwards for the person deciding whether to send a group in.

**A parameter readout reads an input from what the device said and an output from the
evaluator.** A PIR contact is sensed, so it is state and is read off `sensed_values`. A
relay or a color is driven, so it goes through `stores/output.ts`'s `watching`, like
the sheet. Before the page knows the station's clock that shows a dash, which is
`consoleNow()`'s rule.

**The phone is `/surface/<id>`, and the server did not learn the route.** `api/spa.rs`
already hands the app to any path it holds no file for, so a deep link survives a
reload. `/surface` alone is the list. The root layout drops its top bar, its keymap
(Space is Go on a desk, and a phone with a keyboard attached must not Go) and its
cover on that path.

**Disconnected, the phone keeps its page.** The workspace answers a lost socket with a
full-screen cover. On a phone that would hide the last thing the runner knew, so the
surface dims its tiles, makes them unpressable, and puts a banner over them with "try
again now". A press that went nowhere would read as one that worked. The cover still
shows before the first connection, when there is nothing behind it. The
`stores/connection.ts` store is how the page learns this, because only the layout holds
the socket's callbacks.

**The link a phone is given is never `localhost`.** A desk opened at `localhost` would
hand the phone an address that is the phone itself. The `stations` row's `http_addr` is
no help either, because it is what the listener *bound*: `0.0.0.0` on a station told
nothing. So the link is built from the station's own interface inventory
(`station_networks`): the IPv4 addresses of interfaces that are up and not loopback or
link-local, with a VPN tunnel last. There is a picker when there are several.

**Locked, the panel is the surface.** A desk can run the maze from the same tiles, and
the link and QR sit beside it. Unlocked, it is the tile list with the preview beside it
at a phone's width. Every edit is one write of the tile list inside a gesture, so one
change is one Ctrl-Z.

#### Traps

- **`npm i` rewrote the lockfile's view of Playwright.** Playwright is in the
  committed lockfile but not in `package.json`, as an optional instrument (`demo.sh
  --measure-browser`). Installing anything prunes it out of both the lockfile and
  `node_modules`. The lockfile here was rebuilt from the committed one with the one new
  package added. Whoever adds a dependency next will meet this too.
- **A preview stacked under its editor is a preview nobody sees.** The first editor put
  it below a list fourteen tiles long. It now sits beside the list at a phone's width,
  and only stacks when the tile is narrower than both.

#### What is not done

- **Never opened on a real phone.** The screenshots are a 390 × 844 viewport at three
  times density in Chromium. Safari's handling of `100dvh`, the safe-area insets and a
  socket in a backgrounded tab are unverified.
- **No editing on the phone**, deliberately: a surface is built at a desk. There is no
  drag to reorder either, only up and down.
- **No surface is seeded** into a new show or the demos.
- **A station with its HTTP listener restricted to one cable** may list an address in the
  picker that the listener is not on. The picker offers every address; it does not read
  the `http` binding.

```
cd frontend && npx vitest run src/lib/surface.test.ts   # names, colors, positions, edits, the link
cargo test -p pult-schema surface                        # a tile's shape on the wire
```


### 73. A jaw on a fader, to a voice

Programmer takes, built 2026-10-21 for the Heinz Horror Garten. A skeleton's mouth has
to move with its voice, and the way that gets made is somebody listening to the clip and
moving a fader. Then the head on a second pass, then the arms, and a better second half
of the jaw on a fourth. Task 66 recorded only from an armed DMX input. The *What is
next* entry written for this had eight questions, answered below, and left the list
when it was built.

**`Timeline::recording` is a source, not an input.** `RecordSource` is `Input(id)` or
`Programmer { release }`, still SYNCED and still armed with the timeline's own `record`
command: `{ inputId }` as before, or `{ programmer: true, release? }`. Nothing about it
is persisted, so no stored shape changed and `SCHEMA_GENERATION` stays 6.

**Touch-scoped, not selection-scoped.** A pass records every key that *changes* while
the timeline rolls, from the moment it is first touched. A key already held when the
pass began, and never moved, is not in it. That is what lets the head be recorded over
the jaw without the jaw being recorded again, and it cannot be missing a fixture the way
the selection-scoped recording task 66 declined could: whatever you moved is in it.
A held *effect* is not recorded. It is a shape with no change points.

**The leader records it.** The programmer is SYNCED, so every station sees every write,
and a take stored by each of them would be one take three times. The leader already
fires the events and owns the show clock. The engine hands the input manager a
snapshot of the programmer after each write it applies, while a timeline armed at the
programmer is running here and this station leads, and at no other time. The input
manager learns who leads with the timelines. A failover mid-pass ends the pass on the
old leader, which stores what it has, and starts one on the new.

**A change is timed when the leader applied it, with no `at` of its own.** A fader on a
tablet is a network hop late: a few milliseconds on a wired show network, tens on a busy
wifi. That is small beside the reaction time of a hand following a voice, and it is what
a track's `offset_ms` nudge already exists for. Stamping every write with the page's
`at` would have meant every writer of the programmer carrying one (faders, the values
panel, the command line, a wing, a plugin) for a correction smaller than the thing
being recorded.

**A pass is spliced into the take that is playing the key.** This is the decision that
cost the most thought. The evaluator takes one track per key, the latest in the list,
and a track that has started never says nothing again. So a second track carrying the
jaw would not *layer* over the first: it would hide it from its own first point and
hold its last value for the rest of the song. `model::takes::merge` instead splices each
key a pass touched into the track already asserting it. The old take runs up to the first
touch, then the pass, then the old take again from the moment the pass ended, resuming
at the value it had there. A key no track holds goes into a new one. That is punch-in on
touch with latch to the stop, and it means a skeleton built from four passes is usually
one or two takes, each of them one write of `tracks`, so each pass is one Ctrl-Z.

**The faders are given back when the take is stored**, as an option that defaults on.
Programmer beats track, so a jaw fader still held after the Stop beats the jaw take for
ever and the operator plays it back and sees nothing move. Released the way Clear does,
entry by entry, and a parked entry stays parked.

**No thinning.** A fader writes at frame rate and the pass keeps every change. A point is
nine bytes, so a jaw at 60 Hz is about half a kilobyte a second, and a thirty-second
scare with four keys is under seventy. Simplifying within half a byte was considered and
declined: the articulation of a mouth is exactly the detail a line simplification
rounds off, and there is no size problem to solve. A value that did not move still
writes nothing.

**A loop is a rehearsal.** Task 69's looping end is what an operator wants for this: the
scare going round while they get the jaw right. So a jump closes the pass, stores it, and
starts the next one at once, still armed, carrying on from what the programmer held. Every
lap you touch is a pass and each one is spliced into the take the last one made. The
faders are given back only at the final stop, since releasing on a wrap would take the
fader out of a hand that is still moving it. Rehearsing to the sound needs nothing extra:
a timeline's clips play while it records, because recording only reads the transport.

#### Traps

- **A snapshot sent before the transport it belongs to is put on the wrong lap.** A loop
  wraps inside one timelines pass, and the timelines are only handed to the input manager
  by the *next* one. The first write after a wrap was placed against the old transport,
  at a position past the end of the loop, and clamped into the lap that had already ended.
  `feed_take` now tells the input manager about any transport that moved before it sends a
  snapshot. The ordering rule is that simple, and the looping test is what found it.
- **A loop can be shorter than a second.** The first jump rule was symmetric at a second,
  which is the clock's step threshold, and an 800 ms scare never wrapped as far as it
  could see. Backwards is now 20 ms, the threshold under which the audio station corrects
  nothing at all, so anything further back is a loop or a locate. Reading a real backward
  correction as a jump stores a pass early and splices the next into it, which plays the
  same. Forwards stays a second, the largest correction the chase makes without locating.
- **Two points at one position are one point.** When a pass runs right up to the
  punch-out, the old take's resume would land on the pass's last point and replace it.
  It goes a millisecond later instead.

#### What is not done

- **The last move before a Stop, in the same burst of writes, is lost.** The engine
  feeds the take at the end of a burst, so a fader write and a Stop applied together
  are seen in the order the passes run, not the order they arrived. A per-write hook in
  `apply_set` would fix it. The case is a hand moving a fader and pressing Stop within
  the same millisecond.
- **A take is still held in memory until it is stored**, as task 66's are. A looping
  rehearsal stores every lap, so it loses at most one.
- **A page on another station sees "armed" and not the count.** `takes` is LOCAL to the
  recording station, which holds the pass in its memory.
- **An input take does not split at a loop.** Its change points would run backwards at
  the wrap. It wants the same `jumped` rule, and the same splice.
- **After a splice, the pass's last value holds until the old take's first point**, where
  the old take had not started yet at the punch-out. A track cannot say "nothing" again
  once it has started, so there is no way back to the layer underneath.
- **Never tried on a skeleton.** The test drives an Art-Net output at a socket it holds.

```
cargo test -p pult-backend --lib model::takes   # touch, splice, resume, the jump rule
cargo test -p pult-backend --test takes          # a take stored, played, overdubbed and looped
cd frontend && npx vitest run src/lib/takes.test.ts
```

### 74. A strip the console draws, and one the node does

Pixel strips, built 2026-10-21 for the Heinz Horror Garten against
`OpenHaunt/node/docs/14-pixels.md` (firmware `25376bc`). A V0 node has two WS2812
outputs, each a **head** of its own, and each patched in one of two modes for the night:
`effect`, where the node draws every pixel from nine parameters, or `sacn`, where the
console draws every pixel and the node maps universes onto the strip. Task 11 left
"per-pixel WS2812" open. The *What is next* entry asked seven questions, answered below,
and left the list when it was built.

**One fixture per head, and head 0 hashes as it always did.** `NodeDescription::for_head`
is what a head says about itself, and `head_type_from` builds its type from that alone,
so two strips no longer collide on one color. A node without heads is, field for field,
its own head 0, and `fixture_type_id` hashes it through a mirror of the description as
it was before heads (`hashed` in `openhaunt.rs`): the schema writes an absent head as
`null`, which the browser wants, and a `serde_json::Value` would have sorted the keys. A
test pins the exact bytes a relay was always typed by. Head *n*'s fixture id is a v5 of
serial and head, so two consoles adopting one node make the same rows; head 0 keeps the
fresh id it always had and is found by its address. `FixtureAddress::OpenHaunt` gained
`head` and `strip`, both defaulted.

**"Rebuilt whenever the node describes itself" is now true.** `FixtureTypeSource::Node`
had always said so and nothing did it. `DeviceManager::retype` runs on every resolve:
each head's fixture is moved onto the type its description builds now, and a stored
type of that id is rewritten when it differs (which is how a node's effect list reaches
the Effect port's slots). Only Node-sourced types are touched, and a type a fixture
leaves behind stays: a cue may still name it.

**The mode lives on the strip's address, and the show is the truth.** `PixelStrip` sits
on the head's `FixtureAddress::OpenHaunt` the way a DMX mode sits on a DMX address,
because it is where the bytes go and not what the light can do. Adoption takes on
whatever the node is running. `device.strip` (a station RPC, attributed, one gesture)
changes it; the station then `PUT`s `/api/v1/pixels/<n>`, asks the node again, and
re-types. A check every five seconds compares every adopted node's strips against the
show and puts back one that rebooted into another mode, was factory reset or was set
from a bench script; that is also what makes an undo or a peer's patch reach the node.
What the node refuses is a fault on its device row in the node's own words, and a 409
says the one thing only somebody at the node can fix: a stored virtual module wins.

**The Effect port is a string with a vocabulary, and the vocabulary is its slots.**
Fades, cues and the programmer already carried `Text`, which steps at the start of a
fade, the right thing for a word. What was missing was the list, which the node gives
as `pixels.effects`: it goes into the parameter's `slots`, the field a wheel's named
positions already use, so no new field and no new rule. `EditableParameter::choices`
reads it and `ChoiceControl` draws a list. A value the list lacks stays shown rather
than being turned into the first word.

**A ranged port is a fader across its range.** A strip's Speed is 0–10 Hz and its
Segments 1–16, and a console fader is 0..1, so full Speed was 1 Hz. `physical_range`
gives every driven number port whose range is not already 0..1 a `PhysicalRange`, its
default is stored normalized, and the connector sends `from + (to − from) · v`, for a
value, a fade's destination and a shape's ends alike. A *sensor's* range is left alone:
a reading arrives in its own units and is kept as it came.

**In `sacn` mode a pixel is a fixture.** The alternative was one fixture with a cell count
and a repeating layout, which would have needed the evaluator, both compilations of it,
the corpus and every consumer to learn what a cell is. As fixtures, spread, phase,
width, the chase order, the sheet, the wire view and the sACN rendering all work with
nothing taught: a cell is a DMX-addressed fixture of the shared `Pixel RGB`/`Pixel RGBW`
type (channels always R, G, B, W; the node reorders for its own wire), hung off one
scene object that *is* the strip, at `pitch_m` along its X. `pixels::plan` is pure and
says what a patch takes: the head's new address, cells created, moved or deleted, the
object and type if missing, and a saved group of the cells. Cell ids are derived from
serial, head and index, so a strip that shrinks and grows finds pixel 37 again with
whatever a cue captured against it. The spill rule is the node's (170 RGB or 128 RGBW a
universe, the first holding what fits after the address) and is written once here and
once, independently, in the simulator.

**A strip's cells are one selection, by what they hang off.** `SelectionTerm::Hanging`
is new: everything hung off one object at any depth, placed or not. In both evaluators
and in `selection-queries.json`. The strip's group is `Hanging` kept to the cell type,
in manual order along the strip, and *Select pixels* in the Devices panel recalls it.

**The frames go the way a gateway's universe always went.** A strip in `sacn` mode is a
node that reads universes, which the OpenHaunt connector already fed unicast to
gateways. `DeviceEntry::universe` became `universes`, the gateway's plus every strip's,
and the wire view's section is *sACN to the nodes*. No sACN output row to create or keep
right, and the leader-only rule the connector follows is the hot spare's already.

**It costs less than a millisecond.** Ten nodes of 1024 pixels with a sine on every
one, 70 universes, evaluate and render in a median 0.82 ms per frame, worst 1.08 ms, in
release (`pixel_frame_cost`, ignored, printed, never a gate). Cells need no fast path.

**The rig draws a pixel as a dot.** `FixturePhysical::pixel` says a type is a point of
light with no beam: no cone, no pool, never the brightest spotlight, a sphere glowing in
its own color.

#### Traps

- **A body made before the types arrived stays a lantern.** The rig view caches a body
  per fixture, and a cell whose type had not reached the page when its body was made
  drew as a 34 cm cylinder: 120 of them were a white wall. The geometry is set every
  frame now.
- **A `"head": null` would have re-typed every node in every show.** The first cut put
  `skip_serializing_if` on the new fields to keep the hash, and ts-rs warns on every
  one; the mirror is what keeps both the hash and the warning count where they were.
- **The simulator's sACN listener waited on whoever read its frames.** A gateway's
  frames went into a bounded channel with an awaited send, so a test that never read
  them would have stopped the strips counting too, once both shared the socket. It
  drops a frame instead of waiting now; found by reading, not by a failure.

#### What is not done

- **Never run on a strip.** The simulator counts frames and keeps the last image per
  universe; the colors on real LEDs, RMT timing and multicast joins are the firmware's
  unverified list.
- **10,000 cells is 10,000 fixture rows.** Rendering them is cheap; a patch panel and a
  sheet listing them are not designed for it, and the rig view has a mesh per cell.
  Instancing the bodies (`rig-viewer-remainder`) would take that.
- **The Values panel reads a ranged parameter as a fraction**, Speed at 10% rather
  than 1 Hz. `PhysicalRange` is there to be read; no panel reads it yet.
- **The Effects panel spreads in patch order**, not the group's manual order. Cells are
  created in strip order so the two agree, but a strip patched after somebody reordered
  the fixtures would chase in the wrong direction.
- **The simulator does not re-announce `desc`.** Every resolve refetches `/info` anyway,
  and the console asks again itself after a `PUT`, so nothing here waits on it.

```
cargo test -p pult-schema pixels                     # the spill, the plan, the put-back rule
cargo test -p pult-schema openhaunt                  # heads, the old hash, ranged ports
cargo test -p pult-backend --lib devices::e2e        # adopt a V0, patch a strip both ways
cargo test -p pult-backend --lib connectors::openhaunt   # a chase arriving at the node
cargo test --release -p pult-backend --lib pixel_frame_cost -- --ignored --nocapture
cd frontend && npx vitest run src/lib/strips.test.ts
```

### 75. Fire on a strip, and a pool to keep it in

Effects programming, built 2026-10-21 for the Heinz Horror Garten. The user named four
things wrong with the Effects panel: no preview, too many form fields, no library, and
nothing for a pixel strip. Task 68 had already left "an effect pool" undone. The *What is
next* entry asked six questions, answered below, and left the list when this was built.

**A pool entry is a template, and a template is layers.** `effect_templates` is a
PERSISTED collection of `EffectTemplate { id, name, layers }`. A layer is everything an
effect spec is except what the selection decides: curve, rate, ends, width, direction,
spread, and the parameter it drives. Fire is two layers, intensity and color, and Apply
is one act over both. A layer reaches the fixtures in the selection that have its
parameter, and one nothing selected can take is left out rather than refused, with the
panel saying so. `spread_cycles` is new: how many cycles the spread covers across the
selection. On a strip that is "segments", and on a row of heads it is how far apart they
run. `phases(spread, n, cycles)` wraps the old phases into one cycle.

**A copy, not a reference.** Task 68's preset rule does not fit. A spec's phase is a
number per fixture, worked out from a selection that is gone by the time anybody edits
the template, so an edit could not reach a running effect without rebuilding a spread
nobody can rebuild. Applying copies, and `EffectSpec::template` (optional, defaulted)
records where the copy came from. Updating a pool entry changes the next apply and
nothing that is running or stored, and the panel says so when you press Update.

**Seeded on a new show, strictly.** Nine Halloween templates: flicker, candle,
lightning, heartbeat, fire, chase, breathing, police and strobe burst. They are seeded by
the engine when `seed_the_show` has just made the show row. That is a stricter gate than
the sheets' (an empty collection), so a pool somebody emptied stays empty, and a show
made before this existed is not handed one. Unattributed, like the show row, and the
counts test pins that: a fresh show's first Ctrl-Z reaches the operator's own first
change. Their ids are v5 names, so two builds agree on what "Fire" is.

**Two shapes that never repeat.** Flicker, candle and fire fit the model as it was only
if every cycle is the same flicker, and lightning that strikes the same way every seven
seconds is not lightning. So `pult-render` gained `Shape::Flicker` (smooth value noise,
eight knots a cycle) and `Shape::Lightning` (a burst of one to three falling flashes at
the top of the cycle, inside `width` of it, in seven cycles of ten). Both read the
*absolute* cycle count through the new `traveled()` and hash it, with integer
arithmetic only (SplitMix64's finalizer, 24 bits kept), so the station and the browser
agree to the bit. That is pinned by five new `driven-values.json` cases read by both
compilations. The hash is salted with the fixture's phase: a random spread makes every
candle flicker on its own, and an even spread makes the whole rig strike at once. Heartbeat,
chase, police and strobe burst needed nothing new: they are step lists and square waves.

**A node never runs those two.** `supports()` asks a port for the shape by name and no
node advertises `flicker` or `lightning`, so the console streams values to it, as it
does for anything a node cannot run. The node's own pixel effects (task 74) are a
different thing with the same names: for a strip in `effect` mode the panel offers the
node's effect list instead of building one.

**The preview asks the evaluator.** `pult-render-wasm` exports `effect_values` (a list of
running effects at a moment, packed like `evaluate`) and `shape_level` (for drawing a
waveform, including the two that hash). The preview evaluates exactly what Apply would
write, per layer, and combines them per fixture, color scaled by intensity, one cell
per fixture in selection order. It animates only while an `IntersectionObserver` says it
is on screen and the tab is not hidden. TypeScript's `curveLevel` keeps the five
periodic shapes it always had and asks the wasm for the other two, so there is still no
TypeScript copy of anything that could drift.

**The picture is the control.** Drag across the waveform for rate (doubling every 120 px,
measured from where the drag began), drag the dashed line for a square's duty or the
storm's window, and drag the two level tabs for low and high. Drag the handle over the
preview for `spread_cycles`, snapped to quarters. A Float step list is a grid you click
or paint. Every drag is one gesture. The numbers are still there, under *Numbers*.

**Order is the selection's.** The old panel filtered `$fixtures` by membership, which is
patch order: task 74's leftover. It reads `$selection` now, so a strip's cells recalled
with *Select pixels* chase along the strip, and a saved group chases in the order it
was saved.

**A pixel has no dimmer.** A strip's cells carry a color and nothing else, and nearly
every look in the pool is an intensity. So `templateApply` gives an intensity layer to a
color-only fixture *as* its color: white scaled by the level, step values included.
It does that only where the template does not say what color the fixture is, so fire on
a strip is its color layer, which already flickers. The strip controls (from the start,
from the end, mirror, segments, lit part, a gradient of as many colors as you like) are
all the existing spread machinery: `Linear`, `Reversed`, `Center`, `spread_cycles`,
a square's width, and a color step list run across the cells.

**A fader reads in its own unit.** `EditableParameter::physical` carries the type's
`PhysicalRange` through to `Fader`, and `units.ts` writes the readout, so a strip's Speed
reads `1.0 Hz` rather than `10`. A parameter with no range reads as a percent, as every
fader always did. Task 74's other leftover.

### The traps

- **A layout written by `addInitScript` is written on every navigation.** The first rig
  screenshot reloaded the page and came back as the panels it started with. A page that
  needs a second layout needs a second page.
- **`stopPropagation` on a handle hides the drag from the gesture.** `asOneGesture`
  listens on the element that captures the pointer, so a handle that stopped the event
  made its drag a stream of separate undos. One listener reads `data-drag` instead.
- **`a_restored_show_is_the_show_as_it_was` flakes**, about one run in five of the
  `shows` binary, on this commit and on the one before it. It reads the restored file and
  then asks the console, which may still be between stations. Not widened here; recorded.

### What is not done

- Nothing has been looked at on a real strip or under real haze.
- Editing a pool entry does not reach a running or stored effect, by design.
- The node's own effects cannot be stored in the pool: they are values, not a shape.
- The preview has no picture for a position effect beyond a level.

```
cargo test -p pult-render effect                      # the two that never repeat
cargo test -p pult-render-wasm                        # the corpus, natively
cargo test -p pult-schema effect_template             # the seeded pool
cargo test -p pult-backend --test counts              # seeded unattributed; an apply is one undo
cd frontend && npx vitest run src/lib/effectPool.test.ts src/lib/evaluator.test.ts
```

### 76. A garden that runs itself, and a loop that did not

A fifth demo, `--demo garden`, built 2026-10-20 for the Heinz Horror Garten, and a fix
that went ahead of it. It had four questions to answer first — whether a maze needs any
code, how a demo patches nodes nobody has adopted, where a demo gets sound from, and why
the simulators were never found on this machine — and the answers are below.

**First, the loop.** Task 71's screenshot run once saw a timeline that "ends 0:16 and
starts again" run on to 1:46, and four tries did not repeat it. A test did, every time:
a 200 ms loop with nothing else happening on the station wraps once and then runs on.
The pass that acts on an end worked the next deadline out from the timelines it had read
*before* the loop's own Play — where the playhead was still past the end — so it
scheduled no wake at all. And nothing else woke the engine either, because the Play's
write leaves the output version equal to the one the same pass then pushes. It hid in
every earlier test because something always woke the loop: a fader, a watched parameter,
the audio station correcting an anchor. The deadline is now worked out from the
timelines as they stand after the end was acted on (`a_loop_goes_round_on_an_idle_station`).
An idle station on a night with the house in is exactly the case, so this is the defect
that would have been heard.

**No code knows what a maze is.** Four areas: 1 and 2 count groups in and out on two
PIRs into `Area n inside`, and a `Gate` over `Not(inside) And Maze open` lets the first
group into an empty area set the scare off and nobody behind them; 3 and 4 have one PIR,
and the scare timeline's own length is the lockout (`IfRunning::Ignore`). The traffic
light is two relays on the Entrance node driven by `SetParameter`: red on area 2
filling or the maze shutting, green on area 2 emptying while open or the maze opening
with area 2 empty. Green is the relay's *home value*, so a show that has just opened
says "go" before anybody has walked through. Every rule is a flow an operator can open
and change, which was the test of task 69: a haunt needs no code.

**A scare is a timeline**, as decided: a GoToCue into the area's own stack at zero and a
Go back to Rest a second before its end, a scream in the area's Dante zone (station
channel 3 + area), a bang from the node's own loudspeaker (`Node { mode: Clip }`), and in
areas 2 and 4 a skeleton's take recorded against a laugh. The ambience is a 16 s bed that
loops on the timeline's end. The IBC tanks are Fire, Candle and Flicker out of the pool
(task 75), applied the way the panel applies them; the gate breathes.

**The nodes are patched the way adopting them would patch them.** Ten V0s with fixed
serials (`v02a01`…`v02a10`, the prefix naming the revision, five of each), a fixture per
head with ids and types from `openhaunt::head_type_from` and `head_fixture_id`, and the
two strips in `sacn` mode planned with `pixels::plan` — whose cells hang off a strip
object the demo places. So a
real node or a simulator with one of these serials is adopted the moment it is found, and
its strip is put into the show's mode (seen: both sACN strips switched on the sims within
a second). What a V0 says about itself is `garden::V0_INFO`, held to the simulator's own
description by `the_garden_describes_a_v0_as_the_simulator_does`; a drift there would be
ten nodes retyped the moment they came up.

**The sound is generated, deterministically.** Wind, a scream, a bang and a laugh as
PCM16 at 22.05 kHz from a seeded noise source, so the files and their shas are the same
every time, and the skeleton's take is written to match the laugh — jaw open on each
"ha", head turning, arms up and down. `demo::seed_with` hands the Garden the station's
asset store; `seed` without one still seeds every timeline, flow and surface, silent.

**The phone surface "Maze"**: the traffic light, each counting area's occupancy and a
reset, the two single-PIR scares, the maze open/shut, the ambience and the garden look.

### The traps

- **The simulators were never found on this Mac because this process may not multicast.**
  `mdns-sd` skips every interface it cannot send on with "No route to host" at `debug`,
  so both the console and the node browsed an empty network and said nothing; unicast to
  the same LAN went through. That is macOS's Local Network privacy setting applied to
  whatever app started the process — here the agent's shell. It will be the same on site
  for any app nobody allowed. `infra::net::say_if_multicast_is_refused` now `warn`s once,
  with the remedy, from every mDNS daemon's setup; the simulator says the same. The rule
  also stops multicast sACN leaving. `pult-gui` has no `NSLocalNetworkUsageDescription`,
  which is worth checking before the desktop app goes to the venue.
- **The demo test's "nothing hangs inside its bar" rule applies to what is clamped**
  (`mount.is_some()`), not to everything with a parent: a par standing in a tank and a
  pixel on its strip hang off something they are meant to be inside. No existing demo
  had a parented fixture without a mount, so nothing was loosened.
- **A sensor on a simulator is a line on its stdin**, so `demo.sh --demo garden` feeds
  each maze node from a pipe it holds open for as long as the node runs; without a
  writer the node's first read is end of input and it stops listening.

### What is not done

- Nothing of it has met real PIRs, relays or a Dante zone; the zones are channels 3–6
  and a laptop's own output refuses them as faults, which is the right answer.
- Area occupancy still drifts the way PIR counting does; the phone's Reset is the remedy,
  by design.
- The Garden's strip effects are fixed in the demo; there is no "pixel map" of the site.

```
cargo test -p pult-backend --lib a_loop_goes_round_on_an_idle_station
cargo test -p pult-backend --lib demo        # the five, the V0 description, the maze on its sensors
scripts/demo.sh --demo garden                # and the five maze nodes as simulators
echo 'in 4 1' > .demo/Area-1.in; echo 'in 4 0' > .demo/Area-1.in   # a group walks into area 1
```

### 77. A spare that has the sound, and a leader that dies untidily

The rehearsal decision 16 of the Heinz Horror Garten asked for: two stations, the leader
killed in the middle of a scare, and what the one that is left does. Built 2026-10-20.
Its questions were the ones a hot spare is only a word without: does the maze's state
survive, do the flows move and fire once, does a running scare go on rather than start
again, do the outputs move, and does the spare actually hold what it needs to play. Two
defects went ahead of it, and the rehearsal found two more.

**`tests/failover.rs` is the rehearsal.** The Garden on one station, an empty show on the
other joined to it, the whole maze replicated, a group walked into area 1, its scare
running — and then `Running::kill`, which closes the leader's sockets and stops its tasks
without telling anybody, the way the kernel tidies up after `kill -9`. On the spare:
occupancy is still 1 (SYNCED, so it had it all along); the scare's anchor and position
are untouched, so nobody restarted or located it; no Go the scare had already crossed is
fired again (task 66's fired record is kept on every station); the next PIR edges count
once each, 1 → 0 → 2 and never −1 or 4; the traffic light goes red and green with area 2;
and the spare's own row says it leads and runs the OpenHaunt output. `shutdown` would have
been the wrong test: it says goodbye, and nobody yanks a cable politely.

**A spare holds every asset, both ways.** The first run failed on the line that had been
assumed: the spare held none of the scare's sound. Assets are fetched on demand — by a
browser drawing a mesh, by the station that plays a clip — and a follower plays nothing,
so it fetched nothing, and the moment it was promoted it was told to play a scream whose
only copy was on a machine that was gone. `infra::assets::mirror` now asks every peer
what it holds (`GET /assets`, the store's own list, local storage only) every
`MIRROR_EVERY` and fetches what is missing, verified against its own name as every peer
fetch is. **Schema-blind on purpose**: it does not ask which collections name an asset,
so a field that starts naming one tomorrow is covered with nothing changed here. Both
ways, because an upload at a follower's tablet is the same problem pointed the other way.

**A station can be joined by its address.** `session.joinAt { address }` dials a sync
address and takes whoever answers as the leader — the handshake is the only thing that
can say which node is at the other end, so `SyncHandle::dial_peer` now hands back the
`NodeId` beside the address. The Sessions panel has a field for it. Discovery is a
convenience for *finding* a station; joining one is a TCP connection, and a hot spare on a
venue switch that drops multicast, or on a Mac never given Local Network access, must not
rest on the convenience. `demo-session.mjs` falls back to it when the advert never
arrives, which on this machine is always.

**Two defects first.** `a_restored_show_is_the_show_as_it_was` asked the console what it
had open the moment the file said "Act One"; the file is put back *before* the next
station binds the port, so on a loaded machine the request landed in the gap and was
refused. Two neighbors had the same shape — the demo test returned on five fixtures
before the cues were seeded, the list test read `createdAt` before the show row was —
and all three now wait for the thing they assert. Eight copies of the binary at once
failed 24 runs in 24 before and none after. And **macOS Local Network**: `pult-gui` and
`openhaunt-node-sim-gui` carry an `Info.plist` with `NSLocalNetworkUsageDescription` and
`NSBonjourServices` (`_pult._tcp`, `_openhaunt._tcp`, `_mvrxchange._tcp`), which Tauri
merges into the bundle and embeds in a dev binary. Without them macOS refuses multicast
and never asks.

### The traps

- **The tests were writing the operator's recent list.** `shows.rs` named no preferences
  file of its own, and a console records every show it opens beside `preferences.toml`,
  so this machine's welcome screen offered ten temporary bundles the tests had already
  deleted (cleaned up by hand). The binary now names its own once per process. Every
  other integration test binary still reads the real `preferences.toml` — interfaces,
  audio devices — unless it does the same; `audio.rs` and `failover.rs` do.
- **A killed station is noticed at once; a dead one is not.** `kill -9` closes the
  sockets, so the peer sees the link go and elects within milliseconds. A pulled power
  cable or a frozen machine closes nothing, and is noticed after `PEER_TIMEOUT` — 16 s of
  heartbeats unanswered. For those 16 s nothing fires: a PIR goes to a broker that is gone
  and a scare is missed. Shortening it is a trade against wifi, and not made here. **The
  user's call (2026-10-20): it stays at 16 s.** Since task 78 the edges of that gap are
  queued on the node and arrive late rather than not at all.
- **The nodes move by mDNS.** A promoted leader starts its broker and posts its address to
  every adopted node it can *see* (`adopted_and_online`, from its own browse). A spare
  whose mDNS does not reach finds no node online, tells none of them, and they go on
  retrying the dead leader's broker. Joining by address does not fix that half: a node
  has one broker and no list. The firmware taking an ordered list of brokers is the fix:
  task 78.
- **Two stations in one process share a clock**, and until task 78 a broker.
  `pult_schema::clock` is per process, so the test cannot see the show clock's continuity
  across the failover (task 64's rule). The broker is per door port since task 78, which
  is what lets the same test watch a node change broker.
- **A node voice is replayed, not restarted.** The promoted leader has sent nothing, so
  its first schedule pass sends `play` for every sounding voice with the `at` it started
  at; the node, already playing that voice name, crossfades onto the same position. That
  is right only while the spare holds the same bounce — which is what the mirror is for.

- **The Stations panel reads a station's address as `0.0.0.0`**, the address it bound
  rather than one anybody can dial — so it says which port to join and not which host.
  The Sync section's hint asks for the other console's IP for that reason.

### What is not done

- Nothing of it has run on two Macs, a real switch, or a node changing broker.
- The 16 s of a silent death (kept, by the user's call), and nodes re-pointed only by
  mDNS (task 78).
- `demo.sh --demo garden --two` writes each station's pid to `.demo/station-<port>.pid`
  and prints the rehearsal; it has not been walked through by hand with the sims.

```
cargo test -p pult-backend --test failover   # the leader dies mid-scare
cargo test -p pult-backend --test shows      # restore, demo and list, waiting properly
scripts/demo.sh --demo garden --two          # then: kill -9 $(cat .demo/station-7700.pid)
```

### 78. A node that finds the next leader itself

Task 77's open half, built 2026-10-20 on the user's call: nodes have to reach the new leader's
broker after a failover without anybody having found them over mDNS. The other half of that
entry, `PEER_TIMEOUT`, the user decided to leave at 16 s. The protocol is OpenHaunt/node
`docs/15-brokers.md`; the firmware is `oh_brokers` plus `oh_mqtt` (0.4.0).

**A node is told every broker, leader first, and walks the list itself.** At most four
`host:port`s, in `mqtt.brokers` on `POST /api/v1/config` and, retained, on
`openhaunt/brokers`. It keeps them in NVS. When the broker it is on goes, it tries the next
entry after 200 ms, and backs off 1 s, doubling to 8 s, once a whole pass has failed. A new
list whose first entry is not where it is moves it at once. Both channels are needed, for
two different nodes: HTTP for one that is on no broker yet, which is adoption; the retained
topic for one that walked to a leader that has never seen it and so can't post to it.
`mqtt.broker` stays beside the list, set to its first entry, for firmware from before.

**Only the leader's broker takes a node, and that is the whole answer to "who owns it".**
`broker.rs` is now two halves: rumqttd on loopback, which cannot be stopped, and a
`FrontDoor` on the configured port that pipes through to it and is open exactly while the
station drives. Stopping leading closes the door, every node on it drops, and the walk can
only end where the show is being run from. The other design, a broker that starts on
promotion, falls at the same place: rumqttd can't be stopped, so a station that had led and
then stopped would go on holding every node that walked to it, with nobody acting on what
they report. Every station runs no broker until it leads, which is where 1883 was before.

**The list is made of station rows.** `Station::broker_addr` is where each station's door
would be, written the way the device manager advertises its own (`local_ipv4:port`).
`devices::broker_list` puts this station first and the rest by id, so one session always
produces one list. The device manager follows `stations/**` and republishes only when the
list changed.

### The traps

- **A node's input was gated on mDNS.** `handle_mqtt` dropped every input from a serial
  missing from this station's `discovered`, and a node that walked here after the kill is
  exactly that. The rehearsal's node reached the spare and its PIR counted nothing. Being
  adopted is the gate now, which the port lookup already answers.
- **A broker per process was a broker shared by every test in the binary.** It was a
  `OnceLock`, so every `DeviceManager` in a test binary talked to whichever port the first
  one asked for. Harmless while topics were all per serial; a retained list on that shared
  broker would have moved one test's node into another test's console. Per door port now.
- **The door has to be retried on open.** A station replacing another on the same port (a
  show opened) can find the old door still bound: an abort lands at the next suspension
  point (task 52's rule). `FrontDoor::open` retries for two seconds.
- **esp-mqtt reconnects to the same URI on its own**, which is the one thing a list must not
  do. The firmware turns auto-reconnect off and drives the walk from a timer
  (`esp_mqtt_client_set_uri`, `esp_mqtt_client_reconnect`), with a generation number so a
  retry meant for a client that has since been replaced is dropped. The client's lifecycle
  takes a lock of its own: the backlog lock is taken by the client's task, which stopping a
  client waits for.
- **The door was named by the route table, and a lighting network has no route.**
  `local_ipv4` asks which way a packet to the internet would leave; on an isolated show LAN
  the answer is loopback, and every node would have been told to walk to 127.0.0.1. Each
  station now publishes every address its door is reachable at (`Station::broker_doors`:
  the `openhaunt` cable if one is named, otherwise every non-loopback IPv4, the routed one
  first, loopback only on a machine with nothing else — `infra::net::reachable`), and the
  leader names each station by the door **nearest the nodes it has seen**, by shared leading
  bits rather than a prefix length nobody carries. **One list for every node, not one per
  node**: it is retained on a topic every node reads and also posted per node, a node keeps
  whichever arrived last, and two orderings would be a node flipping between them. The same
  flaw was in the session's mDNS record (now each interface's own address, `addr_auto`, as
  the xchange already did) and in the `sync_addr`/`http_addr` a station publishes, which read
  `0.0.0.0` — from another machine that is the machine itself, so task 77's asset copying
  would have fetched the spare's sound from its own disk on two real Macs.

**`tests/failover.rs` proves the walk.** A simulated Area 1 node is told about only by the
leader (an injected `Resolved`; the spare never hears of it). It is on the leader with
`[leader, spare]` in hand; after `Running::kill` it is on the spare's broker with the spare
first, and its own PIR edge counts a third group into area 1, once. With the list cut to one
entry, the test fails. `openhaunt-node-sim` walks its list by `brokers.rs`, the firmware's
rule in Rust, and queues 32 inputs while it is on no broker, as the firmware does.

### What is not done

- Nothing of it has run on hardware: the esp-mqtt path with auto-reconnect off is written
  from the documentation.
- A station on two networks publishes one `http_addr`, the first reachable address: a peer
  that is only on the *other* network fetches assets from an address it cannot reach.
  Naming the session cable in preferences avoids it; publishing all of them, as the broker
  doors now are, would fix it.
- `openhaunt-node-sim` still advertises itself at `local_ipv4`. Real nodes are unaffected.
- A session of more than four stations lists the first four.

```
cargo test -p pult-backend --test failover          # a node walks its list to the spare
cargo test -p pult-backend --lib infra::devices     # the list, the door, the retained topic
cargo test -p openhaunt-node-sim brokers            # the walk, as the firmware does it
cmake -S test/host -B build/host && ctest --test-dir build/host   # in OpenHaunt/node/firmware
```

### 79. One grammar for every object, and no edit mode

U2 of the UI direction (see *What is next*), built 2026-10-20. The user's calls are
recorded there; this is what they became, and the six questions that entry asked of U2.

**A panel has a category and an icon.** `PanelMeta` gained `category` (Program,
Playback, Automation, Stage, System, Setup) and `icon`, a Lucide component (ISC,
`@lucide/svelte`, imported per icon so the bundle carries only the ones used).
`editable` is gone. The color is the category's (`--cat-*` in `tokens.css`) and never
the panel's: six stay readable, thirty-six would be noise. Each reads at 7:1 or better
against `--bg-chrome`, and `layout/panels.test.ts` checks that from the token file, along
with every registry entry naming a category and an icon nobody else has — read from
the source, so the test needs none of the panels' components to load. Program is
orange, not the console's amber, because amber already means a value the programmer is
holding. A tab is icon plus title, with the category's color along the active tab's
edge; the maximized bar and Setup's nav use the same pair.

**A plugin names its icon from a short list.** A manifest's `[[surfaces]]` and
`[[panels]]` take optional `icon` and `category`. A built-in panel names its icon at
build time and the bundler keeps exactly those; a plugin names one at run time, and
reaching every Lucide icon by name would put thousands into the binary that serves the
page. So `layout/pluginIcons.ts` carries seventeen likely ones, an unknown name draws
the puzzle piece, and a plugin with no category files under Program.

**The `+` is a picker.** `PanelPicker.svelte`, through `Dialog`: a column per category, a
search field holding the focus, arrows and Enter. Open panels are listed as "go to"
rather than hidden, which makes the picker also the way to find a panel buried in a
tab; Setup errands open Setup at that section. What it offers is `layout/picker.ts`,
pure and tested.

**⌘K is a palette, and the palette is a registry.** `commands.ts` holds *sources*: a
function answering what it offers now. The panels, every object of every kind, and the
console's own verbs (the Show lock, the command line) are three sources; a panel adds
commands by registering one, and the palette never learns what a panel is. Sources are
asked each time it opens, so a preset made a second ago is there. Matching is
`fuzzy.ts`, shared with the picker so the two cannot disagree about whether "rig" finds
the 3D Rig. **⌘K used to land in the command line.** It opens the palette now, and the
command line is a palette entry wherever a plugin offers one.

**Objects have one grammar.** `objects.ts` is a registry of *kinds*: how to list a
kind's rows, what a tap does, its verbs, the component that inspects it. Each kind is
registered by a `*.kind.ts` file in `lib/kinds/`, which the root imports with a glob,
so nothing anywhere lists kinds. Registered now: group, preset, effect, surface,
sequence, cue, timeline, flow and variable. From the registry come:

- `Card.svelte`: name, a left edge in the object's color or its category's, a state
  line, a progress bar, an optional level a sideways drag sets. Tap acts; ⌘/Ctrl-click
  or the corner dot makes it the *subject*; right-click or a long-press opens the menu;
  it drags (as `application/x-pult-object`) unless the Show lock is on. The dot is a
  finger's and a pen's way to say "inspect" — they have no modifier keys — and shows on
  hover under a mouse and always on a coarse pointer.
- `ContextMenu.svelte`: one, at the root, so no tile can clip it and there is never more
  than one. Acts first, the kind's own verbs next, then Rename, Duplicate, Delete — always
  last, always in the same place — and a row of swatches for the color.
- `InspectorPanel.svelte`: what every kind shares (the name in place, the color) above
  whatever the kind's own inspector adds. Several of one kind: the shared fields edit all
  of them, as one gesture, and the kind's inspector gets every row. Several kinds: a
  section each.
- The subject is **per browser**, a store beside the fixture selection and never the
  same thing: the fixture selection is a question about the rig, the subject is which
  pool object is being edited.
- `color: Option<String>` on groups, presets, effect templates and surfaces — a field,
  so no generation bump.

Converted to it: the Pools panel (groups and presets), the effect pool, and the list of
surfaces in the Surfaces panel. **Drag to assign** has its first target: a preset card
dropped on a cue row writes the preset into that cue *by reference*, one write
(`presetIntoCue`), keeping each parameter's timing. A surface's own tiles keep their
big-button look: they are what a phone presses, and a card is a desk's object.

**No edit mode, and one Show lock.** `EditToggle` and `stores/editing.ts` are gone. Every
panel reads `canEdit` (`stores/showLock.ts`), which is true unless the Show lock is on.
The lock is a top-bar button, **per browser** in `localStorage`: a SYNCED lock would let
one tablet lock the desk where somebody is fixing a cue mid-show, and let them unlock
every tablet by fixing it; a lock is about the hands at this screen. It survives a
reload, so a tablet locked for the night does not come back unlocked after a cold
restart. Locked, a console acts — Go, recall, play, a fader, a variable's +1 — and every
edit handle, structural menu verb and drag is gone. The phone surface was always
act-only.

**In place, or a dialog: the rule.** *A property is edited where it is shown when it is
one value and Ctrl-Z can take it back. It asks, with Save and Cancel, when one act moves
several things at once, or when nothing can take it back.* Applied:

| Property | How |
|---|---|
| Names, colors, numbers, home values, positions, fades, variable bounds, cue order | In place. A position and a fixture's home values show as values and open their editors on a touch, so the patch table reads as a patch |
| Patching a new fixture | Dialog: name and type, then the next free address |
| A fixture's mode or type | Dialog, saying what moves and which captured parameters stop being sent (it was a `window.confirm`, and only when something dropped) |
| Deleting a fixture type the rig uses | Dialog, with how many fixtures lose their meaning; unused ones delete in place |
| Deleting a pool object, a fixture, a cue | In place: one Ctrl-Z |
| Deleting a scene object with children | Dialog (the existing `DeletePrompt`) |
| A network service's cable | Dialog: a station preference, so Ctrl-Z cannot reach it, and moving it cuts off whoever used the old cable |
| Removing a plugin, forgetting what one left | Dialog: the row comes back with Ctrl-Z, its memory on every station does not |
| Restoring a version | Dialog (as before) |
| A pixel strip's mode | Its own Apply (as before) |
| Quick creates that need a name (a sequence, a type, a variable, a master, a surface) | In place |

**Where it stopped.** The Edit-toggle section of CLAUDE.md is replaced by the rule above.
Panels not converted to cards yet: playback, cues, timelines, variables and flows are
registered *kinds* (so the palette, the menu and the Inspector reach them) but still draw
their own rows. Older panels still carry hard-coded hex values outside the chrome this
touched.

#### The traps

- **`npm i` and the lockfile, again.** Task 72's trap was that Playwright sat in the
  lockfile and not in `package.json`, so installing anything pruned it. Playwright is in
  `package.json` now and the trap is gone. The lockfile was still rebuilt by hand with
  only `@lucide/svelte` added, because npm on macOS also hoists `@emnapi/*` into it,
  which is the platform difference CI's Linux image was set up to avoid. `npm ci` on
  macOS refuses the committed lockfile, before this change as after; Linux is the
  platform it is checked on.
- **A struct literal with a field added in front.** Adding `color` broke forty-odd Rust
  literals. A script that patched them by compiler line number misplaced the second fix
  in any file where it had already inserted a line above it — one landed inside a
  function body. Patch from the bottom of a file up, or one file at a time.
- **A long-press ends in a click.** Without swallowing it, holding a preset to reach its
  menu also applied it. `actions.ts`'s `longPress` eats the click that follows one, and
  ignores a mouse, which has a right button.
- **The automation color failed its own test** at 6.94:1, and moved from `#a78bfa` to
  `#b9a6fc`.

#### What is not done

- Never tried on a real tablet: long-press, the corner dot and drag-to-assign are
  measured in Chromium with a mouse.
- The other panels' own rows are not cards yet, and a preset onto a cue is the only drop
  target.
- No per-kind field derivation from `EntityMeta`: each kind's inspector is written by
  hand, and a kind without one gets the name and the color only.

### 80. A timeline is lanes, and what is on them is an object

U3 of the UI direction (see *What is next*), built 2026-10-20: option A. Three defects went
ahead of it, each a test hearing the machine rather than the console.

**The panel.** A list of timelines on the left, the transport over full-height lanes in
the middle, the Inspector on the right. `TimelinePanel.svelte` was 1427 lines in one
scrolling column — header, transport, end, waveform, then Sound, Beat grid, Events,
Markers and Recordings stacked as forms under it. It is now a shell over
`TimelineList`, `Transport`, `Lanes` and six inspectors, and **nothing is a form under
the canvas**: everything that was is either drawn on a lane or edited in the Inspector.

**What is on a timeline is an object.** `kinds/timeline.kind.ts` registers clips,
events, markers, tempo segments and takes as kinds, with rows read off the `timelines`
collection — so a clip is still a field of its timeline in the schema, and only how it
is reached changed. Clicking one makes it the subject; the Inspector edits it,
whichever panel the Inspector is in; the context menu offers its verbs (go to,
duplicate, rename, delete). A tap on one goes to it, which is what tapping a thing on a
timeline does in every editor; a take's tap turns it on or off, since a take has no one
place to go to. A tempo segment has no id in the schema, so its id is its timeline and
its index (`segmentId`), and `grid` is kept sorted so that index does not move while it
is being looked at.

**The answers to U3's questions.**

- *Lane order is fixed and nobody reorders lanes*: markers, events, one lane per place
  sound goes (in the order its first sound starts), one lane per take. Worked out from
  the content and never stored, because a stored order is one more thing that stops
  matching the content the moment a clip is re-routed. The order is the order a scare is
  read in: where you are, what fires, what is heard, what moves.
- *A sound lane is a destination, not a clip*: everything going to the same speakers
  shares a lane, so "what plays out of Area 2" is one row; clips on one destination that
  overlap take rows inside it (`clipLanes`). After U4 the destination is a speaker zone.
- *A take is one lane with a row per key*, named by parameter — "Jaw", "Pan" — with the
  fixture said once on the take's own line when the take moved one fixture. Drawn from
  `pult_render::outline` through a new `track_outline` in the wasm: the same parse of the
  same bytes the station plays, so a lane cannot draw a take the lamps would not do, and
  there is still no second reader of the track format. Drawn stepwise, because replay is.
- *Zoom and snap on touch*: zoom has buttons (in, out, the whole timeline) beside the
  wheel, and snap is a chip in the transport. Pinch was not built.
- *Narrower than 760 px the list is a dropdown*, and narrower than 900 px the docked
  Inspector hands over to the Inspector panel with a button that opens one.
- *The beat grid draws on the lanes* — a bar line per downbeat, a beat where they fit —
  and its tempo segments are triangles on the ruler with their tempo beside them,
  draggable like anything else. The detector's proposal is drawn over the lanes in its
  own green and changes nothing until *Use this grid*, in the timeline's inspector.

**The Inspector is docked only when there is no Inspector panel.** The panel embeds
`InspectorPanel` itself on its right — the same component, not a copy — while the
layout has no Inspector panel or the timeline is maximized; otherwise it leaves the
editing to the panel. Two places editing one clip would be two answers to "where do I
change this", which is what the Inspector exists to end. With nothing picked up, the
docked one shows the timeline's own settings (`TimelineInspector`: end and loop, who
plays it, position from, speed master, beat grid, recording), which is also what the
Inspector panel shows when the timeline itself is the subject — the transport's end and
record chips select it.

**Tap runs a timeline; selecting opens it.** The list is cards, and a card acts, so a
tap plays or stops — which is what the list is for on a haunt night, twelve scares and
a bed to fire from a tablet. Opening one is the edit act, so it is selecting it: the
corner dot or ⌘-click, or picking up anything on it. Making a tap open was considered
and turned down: natural at a desk, and a list that does nothing when pressed at the
maze. A looping card says which lap it is on and its progress through the lap.

**The grammar on the lanes.** Click picks up and the Inspector edits; ⌘/Ctrl- or
Shift-click adds; a drag across empty lanes is a rubber band that takes anything it
touches, even partly; right-click or a long-press is the menu; Delete removes what is
picked up; a click on nothing locates and gives the Inspector back to the timeline; a
double-click on the event or marker lane writes one there. A drag of several things
moves them by one amount, measured from where the drag began, and stops them together
at the top rather than squashing them onto it; an edge trims a clip, and only when that
clip is the one thing picked up. `timeline/lanes.ts` is all of that as pure functions —
layout, hit test, band, move, remove — under 19 tests.

**Shared stores, not panel state.** `stores/timelines.ts` holds what the panel and the
Inspector both read: the open timeline (per browser, remembered), the detector's
proposal, the playhead clock, and the LOCAL paths — `audio_status`, `audio_output`,
`devices`, `node_audio`, `takes` — through a new `localPath()` in `stores/show.ts`, shared
and reference-counted like the collections and asked again on every reconnect.

**The defects first.**

- `a_node_is_told_every_broker…` subscribed straight after adopting, and on a loaded
  machine the station published the list after the subscriber had arrived. A publish to
  somebody already subscribed is delivered live with the retain flag clear, so the
  assertion that the list was *retained* failed — 4 runs in 36 at twelve-way load. It
  now waits for the list to exist and asks with a second, later client, which is what
  the claim was about: 48 in 48 since.
- The timecode round trip sent sACN to `127.0.0.1:5568` and listened there. That port is
  shared, with `SO_REUSEPORT`, by everything on the machine speaking sACN, so a demo
  running beside the suite took the test's packets and merged its own universe 1 into
  the test's input. `InputConfig::port` (None is the protocol's own) lets an input listen
  elsewhere — also what two stations on one machine need — and the test uses a free
  port. A listener squatting on 5568 failed the old test and passes the new one.
- `npm ci` refused the committed frontend lockfile: it lacked `@emnapi/core` and
  `@emnapi/runtime`, the optional peers of the wasm bindings. Regenerated with
  `--package-lock-only` from a clean copy, the smallest change; Playwright stays in
  `package.json`.

**The traps.**

- *A gesture folds repeats of one path, not several paths.* A group drag writes `clips`
  and `events` each frame and leaves two history rows carrying one gesture; one undo
  takes both back. `dragging_a_clip_and_an_event_together_is_one_row` in the counts test
  asserts exactly that, rows and undo, rather than "one row", which was the first guess
  and wrong.
- *A view stored for a 30-second minimum showed an 8-second scare as a sliver.* The
  default view fits a sixth more than the furthest thing on the timeline, and never less
  than ten seconds.
- *A label column cannot hold "Skeleton 1 · Jaw" four times.* Hence the take's own name
  line and parameter-only rows.

**Not done.** Lane order is not user-settable, by decision. ~~No pinch zoom.~~ Since task 83. A take's
outline is fetched per browser and kept for the page's life. The left list does not
filter or group. Nothing here has been tried on a tablet.

### 81. A clip goes to a zone, and each station says where the zone is

U4 of the UI direction (see *What is next*), built 2026-10-20. A clip used to name output
channels — `AudioDestination::Station { channels }` — and a channel number names one
machine's sound card. The hot spare task 77 rehearsed would, promoted mid-scare, play
"channel 4" of *its* card, which is somebody else's speaker or nothing. So a clip now
goes to a **speaker zone**, named for the room, and each station says which of its own
channels the zone is.

**The answers to U4's questions.**

- *Where a zone's map lives: on the zone, keyed by station.* `SpeakerZone::channels` is a
  `BTreeMap<NodeId, Vec<u16>>`, the shape of `OutputConfig::interfaces` and for its reason:
  the row replicates and channel 4 is a different speaker on every machine. Not in each
  station's preferences, because a show that travels keeps its zones, their colors and
  what plays where, and opened on two new Macs at the next venue it needs only re-mapping
  — which every station can see is missing, by station, since the map is where everybody
  reads it. Preferences would have hidden the spare's mapping from the desk somebody is
  rehearsing the failover at.
- *Mono and stereo, and a mapping of the wrong width.* `SpeakerZone::width` is how many
  channels the zone is, and a station's mapping has to be exactly that many. A stereo bed
  mapped to one channel is refused on the status row by name ("Area 2 is stereo and is
  mapped to 1 channel on booth") rather than played as a downmix because somebody ticked
  one box of two. The matrix cannot make one wider than the zone: a mono zone *moves* to
  the channel clicked, a wider one drops its oldest channel on a click past its width.
- *Unmapped is a fault by name.* `types::zone::station_channels` is the one rule —
  deleted zone, unmapped here, wrong width, or the channels — called by the playing
  station when it builds its deck. A clip the station cannot place is in `clip_faults`
  ("Area 2 is not mapped on stage-rack", the station named by its hostname), and never
  folded onto channels the card has. Resolved **before** a byte is decoded, so the answer
  is there with no file and no device; `AudioStatus::clip_channels` says where each clip
  comes out on this station, which is what a failover changes and what the test reads.
- *A node's loudspeaker is in a zone too.* `SpeakerZone::nodes` lists node speakers with
  how each is reached (stored or streamed), so "Area 2" is Dante channel 4 **and** the
  skeleton's own speaker and one route plays both. Not keyed by station: a node is the
  same node from every station, and the station driving the nodes plays them
  (`types::zone::node_targets`, which `infra/audio/nodes.rs` now walks). A zone that is
  only node speakers is no station's to mix and no station's fault. `AudioDestination::Node`
  stays, for one prop's one bang.
- *Device and channel names are the station's*: `[audio.names."<device>"]` in
  `preferences.toml`, an alias and a list of channel names keyed by the device's own name —
  the key `output` already matches by. A list rather than a map because TOML keys are
  strings. Names change nothing that plays; they are what makes a mapping checkable
  against the patch sheet.

**Where it is edited.** Setup → **Audio** (a new errand panel, `components/audio/AudioPanel.svelte`)
is this station's card — the two device pickers moved there from Settings — its alias
and channel names, the show's zones as cards, and the matrix: zones down the side, this
card's named channels across the top, a click mapping one on *this* station. A channel a
zone is mapped to that the card has not got is drawn past the card's columns and marked,
rather than left off where nobody could take it back. A zone is a kind
(`kinds/zones.kind.ts`): the Inspector edits its width, its node speakers and its notes and
**reads** its mapping on every station of the session — "not mapped" on the spare is the
line a failover rehearsal is looking for. The clip's *Goes to* is now buttons rather than
a select: each zone with its color, its width, and — in the warning color — the problem it
has on the station that plays the timeline; then the node speakers. Lanes are named and
edged in the zone's color.

**The first clip of a show needs somewhere to go**, so dropping one on a timeline in a
show with no zones makes a stereo "Main" on this station's channels 1–2, in the clip's
own gesture: one Ctrl-Z takes both.

**How the station hears about zones.** `ZONE_COLLECTIONS` beside `TIMELINE_COLLECTIONS`;
the engine hands the zones to the audio manager when they move (`tell_audio_zones`) and
`next_wake` counts a moved zone as work, or re-mapping a zone while nothing else happened
would wait for the next unrelated write. The deck's `built` key carries the channels each
clip resolved to, so a zone re-mapped while it sounds moves to its new channels.

**The garden** maps its zones for the station that seeds it — `seed_with` takes the
station now — with the IBC row on 1–2, one channel per area on 3–6 and the entrance on 7;
the two skeleton areas carry their node's speaker as well.

`SCHEMA_GENERATION` is 8: the `Station` variant is gone, and a generation-7 clip routed to
it is a variant nothing in this build can name.

**The traps.**

- *A follower plays nothing, so it resolves nothing.* `tests/zones.rs` maps one zone to
  channel 3 on the leader and 5 on the spare, kills the leader mid-clip, and asserts the
  spare's `clip_channels` is absent before the kill and 5 after it — the absence is what
  makes the after mean the spare resolved it rather than copied an answer. Its own binary:
  beside the maze failover in `tests/failover.rs`, that test missed its 20 s wait for the
  spare to hold the maze twice running, and it passes alone.
- *The playing station is not necessarily the one the page is on.* The picker's warning is
  computed against the timeline's player (its `node_id`, or the leader), not against this
  browser's station, because the station that has to have mapped a zone is the one that
  plays it. Channel *names* are only known for the page's own station, so the picker says
  "ch 4" for another's.
- *A `Vec<String>` of channel names round-trips TOML; a `BTreeMap<u16, String>` does not.*
  A test writes a card name with spaces in it and an empty name in the middle.

**Not done.** ~~A zone's mapping for a station is made on that station's own page — a
browser cannot name another machine's channels, since the names live in that machine's
preferences.~~ Any station's zones are mapped from any station since task 83; the names
are still each machine's own to change. No per-zone level or EQ. A clip cannot go to two zones; a zone with two
speakers' worth of channels can. Nothing has been played through Dante itself.
~~A zone holding Dante channels and a node speaker drew the whole clip red when only the
node was down.~~ A clip half heard is its own state since task 83.

**Addendum (2026-10-21): the flakes task 81 could not rule itself out of.** Four races,
none of them task 81's, each found by running the binary several times at once rather
than by reading it:

- *Every simulated loudspeaker listened on 5004*, the firmware's port, so the first
  simulator on a machine heard every other node's stream — `a_stream_mode_clip_reaches_
  the_node_as_rtp` failed five runs in ten at that load, and the garden's five sims were
  the same bug outside a test. A node may now name its port in `info.audio.stream.port`
  (OpenHaunt doc 13, optional, absent is 5004); the simulator claims a free one, and the
  console sends `start` to whatever the node named.
- *The console subscribed to its four topic shapes in four packets*, so a node could be
  heard online (its retained status had landed) while its input edges were not yet being
  listened for, and a non-retained edge was lost. One `SUBSCRIBE` now carries all four,
  and the broker tests' node waits until it is heard before it says anything.
- *A test slept 160 ms and read the node's output twice*; on a loaded machine the node's
  first sample came later than that and the test read `None` twice. It now waits for a
  first sample and then for a different one.
- *The failover test read both stations' broker doors once*, but the spare's row reaches
  the leader by replication on a two-second report. With the zones test in the same
  process it lost that race; it now waits for both. Checked by building both tests into
  one binary and running it four at a time, twenty times.

### 82. A strip is one fixture, and a cell is part of the kind

The user's call (see *UI direction*, U5): a pixel strip is **one** fixture with
parameters per cell, and a GDTF LED bar is the same thing. Task 74 had made every pixel
a fixture hung off a scene object — the evaluator untouched, and a 1024-pixel strip a
thousand rows in the patch, the sheet and the rig.

**A cell is part of the kind, not a new key shape.** `ParameterKind::Cell { cell, of }`,
spelled `ColorRgb@7` as a key, cells counted from 1. Everything here was already keyed by
`(fixture, kind)` or `(fixture, key)` — the programmer, captures, presets, `live_fades`,
`live_effects`, takes, a mode's `parameter_key`, the wire decoder — and every one of them
carries a cell with no field added and no consumer forked. The precedent was in the enum
already: `Gobo(2)` is an instance index inside a kind. A structural
`(fixture, cell, key)` would have changed the shape of all of those, both compilations of
the evaluator and the track codec, for a number a key can spell. **`pult-render` did not
change at all** — it never knew what a key meant. What did is the one place a key is read
back to its parameter, `FixtureType::parameter_for_key` (mirrored in `patch.ts`), and the
places a kind is *classified* — fade groups, labels, preset tags — which strip the cell
first. `parameter_key` is mirrored into the plugin SDK whole, so its cell arm spells `@`
rather than naming `CELL_SEPARATOR`. `testdata/cell-keys.json` holds the spelling between
the two suites.

**A type says how many cells it has, and each parameter whether it repeats.**
`FixtureType::cells` (0 is no cells) and `ParameterDefinition::per_cell`; a bar's master
dimmer is the fixture's and its color is per cell. `FixtureType::controls()` is the
expanded list — whole parameters once, per-cell ones cell by cell — and is what the
implicit mode, *home*, *set home*, `parameter.value` and the grab iterate.

**A selection picks fixtures, then cells.** `SelectionQuery::cells`, a list of spans
(`from > to` runs backwards) applied to every multi-cell fixture the query answers —
MA's `.`. One list per query, deliberately: a sub-selection is a question about a kind
of place *on* a fixture, and two strips cut differently are two selections. A fixture
with no cells is in whole whatever the spans say. `group::elements` and `selection.ts`'s
`elements` are the ordered `(fixture, cell)` list everything downstream acts on — fixture
order, then cell order — held together by the new `elements` half of
`testdata/selection-queries.json`. The Values panel has a *cells* field; the rig picks a
cell on a click and a run of them on a drag along a strip.

**Setting a parameter lands on targets.** `rowTargets` (programmer.ts): a cell takes a
per-cell parameter as itself, a multi-cell fixture selected whole takes it on every cell,
and a whole parameter is set once per fixture however many of its cells are selected.
`setValueOn` writes them; the Values panel and the Quicksheet use it.

**An effect spreads across elements**, so a chase over two strips and a bar runs along
all their cells end to end, in selection order. *each fixture* beside it restarts the
spread per fixture (three strips chasing in step); it is the panel's choice for this
apply and is not stored on the template. An effect's targets are spelled `fixture@cell`
(`effectPool.ts`), which splits the way a key does.

**`pixels::plan` is gone, and with it the cells' rows, their scene object, the strip's
saved group, `FixturePhysical::pixel` and *Select pixels*.** A strip in `sacn` mode is the
head fixture with `pixels::strip_type` — a color per cell with three or four emitters,
and a mode whose breaks are the universes the 170/128 spill puts it across, its id
derived from count, channel count and start address so moving a strip moves its address
and not its type. `FixtureAddress::dmx_placement` is answered by a DMX fixture and by a
`sacn` strip alike, and `place_channels` asks it rather than matching on the address, so
the DMX family renders a strip untaught. `retype` keeps a `sacn` strip on its strip type
when the node describes itself again. `SCHEMA_GENERATION` is 9.

**A GDTF bar has its cells.** `pult-gdtf`'s resolved channels say which copy of a
geometry reference they came from (`instance`), and the importer makes an attribute on
a referenced geometry per cell and names each channel's cell. One reference is a part,
not a cell: a par that references its single emitter has a color, not "cell 1". In the
corpus the PixelBar has eight cells and the Aura XIP's backlight nineteen.

**Cost.** Ten 1024-pixel strips with a chase on every pixel: **0.88 ms** median per frame
(1.6 ms worst) as ten fixtures, against 0.8 ms as ten thousand — the same order, as it
should be: the same number of `value_at` calls.

**The traps.**

- *A follower played for seconds after joining.* Not this task's, but found by it:
  `tests/zones.rs` failed nine runs in ten from `target/debug` and never from a fresh
  target directory. The standing that decides who plays (and who runs an unowned
  Art-Net output) was set only on the reporter's tick, after the machine's first probe,
  and that first probe reads the directory the executable sits in. The session now sets
  `Network::set_leader` the moment `is_follower` changes.
- *An SVG thumbnail refused the whole GDTF.* The importer preferred `Thumbnail.svg`, the
  asset store does not take SVG, and the refusal took the import with it — the corpus's
  PixelBar could not be imported at all. A thumbnail of a kind the store refuses is now
  skipped; `tests/gdtf_corpus.rs` checks every corpus file plans only what the store takes.
- *A per-cell parameter with no whole key.* A strip has no "strip color" for a cell to
  override: `ColorRgb` on a strip type reads back to nothing. Everything that sets a
  value on a selection had to go through `rowTargets`, including the Quicksheet, which
  first wrote a key nothing read.

**Not done.** ~~A bar with both a master dimmer and per-cell dimmers on one attribute is
read as all per-cell, so its master lands on cell 1. A one-color mode of a bar drives
cell 1's color.~~ Both fixed in task 83. The plan view draws a strip as its body only. ~~The command line's grammar
has no `.` yet.~~ It has, since task 83. A cue captures cells key by key, so a 1024-pixel strip in a look is a
thousand captures. Nothing has run on a real strip or bar.

```
cargo test -p pult-schema --test cell_keys        # the spelling, both sides
cargo test -p pult-schema --test selection_corpus # elements, both sides
cargo test -p pult-backend --test gdtf_corpus -- --ignored   # real bars have cells
cargo test --release -p pult-backend --lib pixel_frame_cost -- --ignored --nocapture
```

### 83. Five things the last five tasks left

Collected from the *not done* lists of tasks 77 to 82, because each is small and none is
worth a task of its own; each landed as its own commit.

**Cells in the command line.** `fixture 3 . 1 thru 20 at 50`, `group 2 . 20 thru 1`, and
a line that begins with the dot (`. 5 full`) cuts what is already selected. The dot is a
token of its own (a lone `.`, the way a lone `-` is one), and after it `+` joins spans
rather than adding fixtures, so the cells come last on a line. A span may run downward,
which `SelectionQuery::cells` already allowed. The cut travels back to the browser as part
of the selection's question — the group's own query with its cells replaced, or the ids
with the cells beside them — and the browser hands it back in `ctx.cells`, so `at 80` on
the next line lands on the same cells.

*Where a level lands is asked, not worked out.* The command line has data access and
could have read the types, but where a value set on a selection lands is a rule —
per-cell parameters on each cut cell, a whole-fixture one once, every cell of a strip
selected whole — that the Programmer already holds as `rowTargets`. A third copy is the one
that drifts, so the rule moved into the schema as `group::targets`, the station answers it
as the `selection.targets` RPC, and `testdata/cell-targets.json` holds `rowTargets` to it.
`. 5` with no level answers `selection.targets` nothing; it only cuts.

*Trap: a whole fixture is not its cells.* `elements` expands a multi-cell fixture with no
cut into every cell, which is right for spreading an effect and wrong for setting a value:
a bar selected whole and set to 80% has to take its master, not eight cells. So a value is
aimed at `targetElements` — the cut cells where the query cuts, each fixture whole where it
does not — on both sides, and `targets` sends a whole fixture to the whole parameter when
the type has one and to every cell when it has only the per-cell one. A fixture whose type
this station has not received takes the kind as itself, the way `__by` treats it; skipping
it broke the group test the moment the rule moved.

*Found on the way:* the plugin had not compiled since presets gained a color (task 79) —
`cd plugins && cargo test` builds the grammar core only, and the component is built by
`scripts/build-plugins.sh`, which nothing had run since.

**A bar's master, and a bar's one-color mode.** One GDTF attribute can be reached two
ways: on the bar (a master dimmer, or the RGB of a one-color mode) and on each cell. The
importer now declares the kind once per way — a whole definition and a per-cell one, told
apart by `per_cell`, which `parameter_for_key` already read keys against — and a channel on
no reference carries the whole key. So the master is `Intensity` beside `Intensity@1..n`,
and the one-color mode's channels are `ColorRgb` and `Intensity`, not cell 1's.

*The rule for setting one, decided:* the **mode** decides, because a kind declared both ways
means two modes, or a master beside its cells, and only the patch knows which. A fixture
selected whole takes the whole key where its mode carries it (the master, the one color),
and every cell otherwise. A cell takes its own key where its mode carries it, and the
whole key otherwise: in a one-color mode the bar has no cells, its one color is all there
is, and setting "cell 3 red" there can only mean the bar — the Programmer says *whole
fixture* beside the row so nobody is surprised. The alternative, letting a per-cell value
silently not reach the output, was rejected: a fader that does nothing is the failure this
console already refuses everywhere else. `targets` and `rowTargets` take a `reaches`
callback (`FixtureType::reaches`, `modeOf`/`modeHas`), and the corpus says which keys each
fixture's mode carries. `testdata/gdtf/mastered-bar` is a three-cell bar with a master and
a one-color mode, so this is tested with no corpus downloaded; the PixelBar, the Aura XIP
and the MVR round trip still hold.

*Trap:* two definitions of one kind made the Programmer count a bar twice — `editableParameters`
keyed rows per definition — so a kind declared twice is one row, reachable if either way is.

**A clip half heard is not a silent one.** A zone can hold this station's Dante channels
and node loudspeakers, so a clip has members; one node offline used to put the clip in
`clip_faults` and draw it red, though the Dante channels went on sounding. Faults are now
gathered per member — the node half keyed by serial, since a zone may hold several — and
`zone::clip_health` puts them against what the destination reaches: *Fine*, *Partial*
with what failed, or *Silent* when every member failed. `clip_faults` keeps its meaning,
nothing plays it, and `AudioStatus::clip_partial` is the new state. The lanes draw a
half-heard clip amber with a red stripe along its foot and say what failed when the
pointer is over it; the clip inspector says *Partly: playing, except node a2 is not on the
network*. Red is kept for silence, because the two are different things to fix with the
house in.

**Mapping another Mac's zones from this one.** The zone→channel map was always on the
zone row, keyed by station; what a booth could not see was the *other* machine's card and
what it calls its channels. Each station now publishes a SYNCED `station_audio` row, keyed
by its `NodeId` and written only when it moves (the `station_networks` rule): the card it
plays through, its alias, its channel count and its channel names. The names are re-read
when `preferences.toml`'s modification time moves, so naming a channel reaches the other
stations without a restart. Setup → Audio's matrix gains a picker over the session's
stations, and maps any of them with that station's names on the columns.

*Trap: a station that joins late was never seen.* The screenshots for this found it, with
the spare started some seconds before it was joined — which is how a spare is actually
switched on. Joining replaces the joiner's state with the leader's, which never held the
joiner's own SYNCED rows; `station_audio` and `station_networks` are written only when they
change, so they were never said again, and the `stations` row, replaced every two seconds,
failed on the leader every time ("failed to apply peer operation") because its create had
gone nowhere. Two fixes, both general: a publisher now skips a write only when its row is
unchanged *and still held*, and the engine takes a peer's whole SYNCED row for an id it has
never seen as the create it stands for. `a_station_says_what_its_channels_are_called` joins
after the spare has published.

*And under it, a worse one: two creates in one table were one write.* With the late join
fixed, the leader still dropped the spare's `station_audio` create as "superseded". A
create is written to `[table, "__create"]`, and the per-path clocks that order concurrent
writes were keyed by that path — one path for every create in a table — so a peer's create
the leader's own create had not seen lost to it, though they were two different rows. The
same bug drops a cue programmed on one console while the other console creates one. A
create's conflict path is now its row, `[table, id]` (`conflict_path` in the engine), and
`a_peer_create_beside_a_local_one_is_another_row` holds it.

*Decided: names are read-only from a distance.* Renaming another machine's channels from
here would mean one console rewriting another's settings file down the sync link, which is
exactly what `LogRaise` refuses to do to a peer's log level; and the act that has to be done
from the booth is the mapping, which is show data and already works. So the matrix says
"its names are its own and are changed on its own page", and maps.

**Pinching the timeline.** A trackpad pinch reaches a page as a wheel with Ctrl held and
many small deltas, so the old fixed 1.2× per event made a pinch a lurch; the factor is now
continuous (`exp` of the delta), the same total whether a pinch arrives in four events or
forty, and capped at doubling per event for a wild device. Two fingers on glass zoom about
the point between them and pan as that point moves — the time under the fingers stays
under them. A second finger turns a pending touch or a band into a pinch (the band is
dropped and the selection it was changing put back); a finger already dragging a clip
keeps dragging it. `timeline/pinch.ts` is the arithmetic, tested; `Lanes.svelte` routes.

**Three small things the screenshots found.** A GDTF states a dimmer's Percent as 0 to 1
— every file in the corpus does — and task 75's unit readout printed a bar's master at
half as "0.50%"; a percent range inside ±1 now reads as a fraction. The Programmer's *In
programmer* list labeled two cells of one bar "Intensity, Intensity" because it used the
round-trip label rather than `displayLabel`, which says "Intensity 2". And Focus framed a
strip as the point at its origin, so a run of cells along it ran out of the side of the
picture; it now takes in the cells as drawn.

```
cd plugins && cargo test -p command-line-core           # the grammar
cargo test -p pult-schema --test cell_targets_corpus    # where a value lands, both sides
cargo test -p pult-backend --lib interop::gdtf          # a master, cells, a one-color mode
cargo test -p pult-schema --lib zone                    # silent, partial, fine
cargo test -p pult-backend --test zones                 # another station's card, by name
cd frontend && npx vitest run src/lib/timeline/pinch.test.ts   # a pinch, both kinds
scripts/build-plugins.sh --debug && cargo test -p pult-backend --test plugins
```

### 84. A hand on the wire, for checking a cable

A channel tester, on the *On the wire* panel's universe sheet. **Test** turns a click
into a selection (shift for a range, ⌘ to add) and the level controls — a slider, a
number, Full, 50%, Dark — force the selection onto the output's wire. **Release**
gives the selection back to the show, *Solo this universe* drops every channel not
forced to zero, and the two arrows are the channel-check walk: the forcing moves one
channel along. The sheet draws the byte that actually went out, so what is on screen is
the proof and not the request. Asked for at the gig, with no fixtures patched yet and
a rig to check cable on.

**What it is.** A `ChannelTest` (`pult_schema::types::output`): per universe a `solo` flag
and a map of channel (1 to 512) to level. Not show data, in no oplog and not in History,
and not replicated. `output.test` is an RPC beside `output.watch`, and the same rule
governs both: **nothing expires; it is recomputed from who is here.** The station keeps one
test *per session* and lets go when the socket closes, so a tablet that loses its signal
cannot leave a light at full — which matters more here than for a viewer, since this is
the one diagnostic that *drives* the rig.

**Where it lands.** After `render_carried` and before the dedup (`dmx::force`), in all three
DMX-family connectors: the forced byte is what the cache compares and what the viewer
reads back. Several sessions on one output merge highest-takes-precedence, solo if any
asks for it. **A universe nothing is patched on is made**, because checking a line before
anything is patched on it is the first use rather than an edge case; but only if the
output *carries* it, since `OutputConfig::universes` is a filter and a test is not a way
round it. A station that has been handed no patch yet draws an empty one for a test, and
for nothing else.

**Drawn at once.** A settled line waits 800 ms between keep-alives, and a channel that
took most of a second to come on under a finger reads as a fault in the cable being
tested. `apply_tests` sets the connector's next frame to *now*, on a change and on a let-go.

**Reaching a peer.** `SyncMessage::OutputTest`, protocol version 9: the shape of
`OutputWatch`, the receiving station registering the test under its own node id with the
peer standing in for a session. It lives on the connection, so a link that drops takes the
test with it, and the page repeats a held test every three seconds so that a link that
*returns* gets it back. `output.test` always sends down the link for a peer's output,
changed or not, for that reason. **Both stations have to run the same build** — a peer on
an older protocol refuses the link, which is the cost of the message at all.

**Said on the row.** `OutputStatus::testing` lists the universes being forced; the Outputs
panel shows an amber *TEST u3* beside the output, and the wire panel a banner with
*Release all*. A channel stuck at full always has a reason on screen.

**Traps.**
- *The connector answers a universe it never carried with another one it has.* Right for
  reading, wrong for a hand: while testing, the sheet is of the universe **asked for**
  (`showing`), drawn as zeros until the first forced frame lands, or the level would go on
  a line the operator is not looking at.
- *Releasing on the way out.* The panel lets go when it moves to another wire and when it
  unmounts, as well as the station letting go on disconnect: a diagnostic that outlived a
  dropdown change would be the same defect from the other side.
- *A reconnect is a new session.* The station forgot everything the old socket held, so
  the page says its test again — and only if it has one.
- *The release must not wait for an animation frame*: a hidden tab is served none. An
  empty test goes at once, and a timer stands behind the queued frame.
- *A rebuilt connector starts with nothing forced.* Widening an output's universe list
  rebuilds the plugin; the reconcile ends with an `apply_tests` pass, compared against
  what each connector was last given.

**And a patching bug the same afternoon.** Five dimmers patched at 1.1 came out as Dimmer 1, 2,
4, 8 and 9. `AddFixtures.svelte` read `names[i]` after each awaited `create`, and `names` is
derived from the fixtures already patched ("the first number after the highest"), so every
fixture the loop made moved the next name. The names and the places are now snapshotted
before the first write. Anything derived from the show that a loop of writes reads again
after one of its own writes has this shape.

**And Clear in MA's order.** The top-bar Clear, Esc and the wing's CLEAR each cleared the
programmer first and the selection on a quick second press. At the gig the operator's MA
habit wanted it the other way round: the first Clear after setting a look drops the
selection and the look stays up. One rule now, in `stores/clear.ts`: the selection, then
the programmer, decided by what is there rather than by a timer, so the three keys agree
at any speed and the button's tooltip says which step is next. MA's third step (clear
active, then clear all) has no counterpart here, because a programmer value *is* output
on this console; a locked value stays parked, as before.

**And a spare goes back to its session by itself.** At the gig the Pi lost power three
times in an afternoon, and each time came back on its own show, out of the session, until
somebody joined it again by hand. A station now writes the leader it joined into
`sessions.toml` beside `preferences.toml` (`infra/session/remembered.rs`), keyed by its
own id because two stations on one machine share that directory, and at start-up goes
back to it every ten seconds until it is in a session by any route. Leaving the session or
starting one of its own forgets it; a failover does not, since the spare that took over
still means to follow the old leader once it is back. Opt-in through `Config::rejoin`,
which both binaries set and every test leaves off, so a test station never goes looking
for a leader from an earlier run. `pult-backend --join host:port` is the same thing told
rather than remembered.

**And the lead goes back.** With a spare that rejoins, a restarted Mini still came back
as a lone station while the promoted Pi went on leading a session of its own — two
leaders, and the Art-Net going out of the wrong one. Now a station promoted out of a
session it had *joined* keeps trying that leader every ten seconds, a bare TCP connect
first so a machine still down costs a refused connection, and when it answers drops its
advert and joins it; if that join fails it takes the lead straight up again rather than
leave the rig with nobody driving. Measured at the gig: the Mini restarted for an install,
the Pi took over and was its follower again 1.3 s later. The user's call, with the cost
named: SYNCED values (a maze's counts) can jump to the returning leader's at that moment.
**A follower that is left behind finds the session.** The audio MacBook joined the Mini
only; when the Mini went, the election named the Pi, a station the MacBook had no link
to, and it sat believing it followed the Pi. A follower with no peers at all now goes back
to the leader it remembers, and if that one is down it joins whoever leads now as a
*stand-in* nobody writes down, and goes home when its leader answers. Measured: Mini down,
the MacBook on the Pi 8 s later; Mini up, back on the Mini 7 s after that. Going home must
not drop the stand-in first — that read to the sync layer as the leader going, elected the
MacBook, and set off a promotion and a handback inside half a second.
**And every restart left the nodes "not on the network".** Two causes, both restarts. A
station coming up is a lone leader for the second before it rejoins, and in that second it
told each adopted node "your broker is me" and then closed that broker as a follower: the
node was found pointing at the audio MacBook. A station that remembers a session now holds
off driving the nodes for up to 30 s at start-up (`REJOIN_GRACE`), and the driving station
tells any adopted node that is not on its broker where the brokers are every 30 s, list
changed or not (`tell_strays`). And a freshly built app is refused multicast for its first
seconds, which left the mDNS daemons started in that window deaf for good; multicast being
allowed again now counts as an address change, which is what restarts them
(`Network::observe`).

Also found: **two joins in a row make a leader**. The second connection replaces the
first, the first one's close reads as the leader going, and the station promotes itself
— which a deploy script that joined after the station had already rejoined by itself did.

**Three more from the same evening, one of them a dark rig.**
- *A plugin killed the desktop app.* `pult-gui` is signed with the hardened runtime, and
  wasmtime compiles a plugin to machine code at load: without
  `com.apple.security.cs.allow-jit` the kernel kills the process the moment a plugin
  loads (exit reason `CODESIGNING`, no error, no log line), and launchd starts it again
  every five seconds. Installing the command line into a show did that to the Mac Mini,
  and the spare's handback made it worse: the Pi took over and handed back on every
  restart, so neither drove the rig. `crates/pult-gui/Entitlements.plist` carries
  `allow-jit` and `allow-unsigned-executable-memory`. Nothing had caught it because no
  show the desktop app had opened before carried a plugin.
- *The command line is carried, not fetched.* The wing types into the command-line
  plugin, and a show made at the venue had none and an Install button that opened a file
  picker on whatever tablet pressed it. The station now embeds the bundle
  (`crates/pult-backend/bundled/`, refreshed by copying `plugins/dist/` after
  `scripts/build-plugins.sh --bundle`), installs it into a show whose roster is empty when
  the show opens (`infra/plugins/builtin.rs`), and the Plugins panel offers it with one
  press (`POST /api/plugins/builtin/{id}`). Not native, deliberately: a port would be
  the grammar, the catalog, the help and the panel again.
- *A console kept to one cable answered nobody on its own machine.* `[network] http =
  "en0"` bound the page to the LAN address, the desktop window opens `localhost`, and the
  window was blank over a working station. A listener bound to one interface now also
  listens on loopback, which reaches no network.

**What is not done.** A test through a *fixture* — pick a lamp, drive its parameter —
which is just the programmer. Forcing on an OpenHaunt node's own ports, which have no
channels. A fade on the forced level, deliberately: a test snaps, so what it shows is
what the cable does and not what an easing says.

```
cargo test -p pult-schema --lib channel_test         # a test, checked and merged
cargo test -p pult-backend --lib connectors          # the table, the overlay, the manager
cargo test -p pult-backend --test wire               # forcing a peer's wire, and the link going
cd frontend && npx vitest run src/lib/dmxtest.test.ts
```

### 85. A timeline hands over to the next one

The use case, from the gig: an ambience timeline loops until a PIR or a phone says go,
then a second timeline runs the scare, and afterwards the ambience comes back. The first
two thirds already existed — `AtEnd::Loop`, a flow from the PIR or a *Button* node (pressed
by a surface's flow-button tile) to *Stop timeline* and *Play timeline* — and the last third
did not: nothing could react to a timeline ending. A *Delay* node as long as the scare would
have done it with the scare's length written twice.

**A timeline event can now do what a flow's action does to timelines and variables**:
`TimelineAction::PlayTimeline { timeline_id, if_running }`, `StopTimeline`, `SetVariable`,
beside the Go, the jump and the Off. So the scare's last event is *Play timeline:
Ambience*, and a chain of scenes is a chain of events. They are run through the flow's own
executor (`TimelineAction::as_flow_action` → `run_flow_action`), so a timeline and a flow
cannot disagree about what *if running* means, and they fire on the leader only, like a Go.
An event exactly at a timeline's end fires: the pass clamps to the end inclusively.

**A locate never replays them.** Jumping the playhead re-applies the latest *sequence*
event per sequence (`tracked_at`) and nothing else: jumping into the middle of a scare
must not start the loop it ends with, and a variable written twice is a count gone wrong.
`TimelineAction::sequence_id` is an `Option` for that reason.

```
cargo test -p pult-backend --lib model::timelines   # an event at the end plays the next one
```

### 86. A re-record punches in, a flash is an object, and a take waits to be kept

Built at Heinz Horror Garten, 2026-10-26, from what recording the skeletons asked for. Four
complaints, and the first was a real defect.

**A re-record wiped what came before the touch.** A pass replaced each key it touched from
where the *pass* began, so arming at 0:00 and catching the jaw at 0:30 cut the first thirty
seconds of the old take too. Each key's window now starts at its own first touch and runs to
the stop — a punch-in — and `store_take` moved into `pult-schema` beside `cut_rows`, so the
station's pass and the merge run the same rule. A key held before the pass and let go during
it is a touch at the let-go, so recording over a stretch with the key released still removes
it.

**A flash is not a take.** The answer to *how is a button told from a fader*, written in
`model/takes.rs`: a key that **appears** in the programmer during the pass and **leaves** it
having held **one value** throughout is a press. Anything else — it moved while held, it was
held before the pass began, it is still held at the stop — is a fader. The rule reads what
the programmer did and nothing about who wrote it, so the wing's flash keys, a surface's
flash tile and anything later all fall under it. A press becomes a `TimelineFlash` (a value,
a start, a length) on `Timeline::flashes`, and `pult_render::compose_with` lays flashes over
the composed rows: over a flash the flash plays, at its end whatever was there carries on,
and nothing is cut — so a second pass adds presses. Compiled twice like the rest; the wasm's
`compose_track` takes the flashes as a third argument. Each is an object kind
(`timeline-flash`) with its own Inspector, drawn as an amber block on its parameter's row,
dragged to move and stretched by an end.

**Nothing merges until somebody says so.** A pass is an asset the moment it stops and a
`PendingPass` on the PERSISTED `Timeline::pending`: the asset, each key and where its window
starts, where the pass stopped, and its flashes. The page that armed the recording says who
it is (`armedBy` on `record`, a per-tab id in `sessionStorage`, kept as the SYNCED
`armed_by`) and opens *Keep the take?* by itself; every other page shows a chip in the top
bar, because a tablet that armed and went to sleep must not strand the take. A row per
parameter with its take and its flashes ticked apart; `take.merge` writes what was ticked
and `take.discard` writes nothing, each clearing the review, under the caller's name and in
one gesture — so one Ctrl-Z of a Merge puts the take back up for review, and the station
never answers for anybody.

PERSISTED rather than SYNCED, decided because of the failover: a SYNCED review survives a
leader going away only if a follower was up at the time, and not the whole rig restarting.
The asset is mirrored to the spare like any other (`infra::assets::mirror`), so either
station can merge. And `flashes` and `pending` are `Option`s, the stated cost of
`from_columns`: a non-`Option` column added to a show that already exists is a show that
does not open. No `SCHEMA_GENERATION` bump — adding a field is free.

**A take's points are editable.** With one take picked up its change points are handles:
dragged in time and level (a number moves; a color or a switch moves only in time), added
by a double-click on the row, deleted with Delete. Letting go encodes that one key through
the wasm's `encode_key`, posts it to `/assets` and points the row at the new sha — one write,
one Ctrl-Z. The recording the row pointed at is never rewritten, so a slice of the same
recording on another row is untouched. The Recordings lane's lower edge drags its rows
taller, kept per browser (`takeRowHeight`), because a jaw is read in a row's height.

**The traps.**

- *A pass of nothing but flashes has no recording.* Its `asset` is empty and it has no keys,
  so the merge never makes a row pointing at nothing.
- *A take off a wire is a whole capture.* Every key was listening from the start, so its
  window starts where the take started — punch-in is about a hand, and a wire has none.
- *The faders are given back at the stop, before the review.* Between the stop and the
  Merge the stage shows what is under the take. Releasing at the Merge instead would have
  held a value nobody was touching for as long as the dialog sat open.

**What is not done.** A Go, Back or Off taken during a programmer take still lands straight
on the timeline as an event (`record_sequence_act`) and is not in the review. A take off a
wire is reviewed, but cannot yet be reviewed key by key from the input's own panel. There is
no `compose` corpus beside `driven-values.json`; the composition is one implementation, and
its tests are in `pult-render`. The live preview while recording still draws a press as a
red stretch rather than an amber block. Nothing here has been tried on a tablet.

```
cargo test -p pult-render compose          # flashes over takes
cargo test -p pult-backend --lib model::takes   # punch-in and the flash rule
cargo test -p pult-backend --test takes    # a real station, merged through take.merge
cd frontend && npm test                    # lanes, takes
```

### 87. Folders for every pool

Built at Heinz Horror Garten, 2026-10-26: the show had grown past the point where a flat
pool of timelines, sequences and presets could be read. Folders on every kind a pool shows.

**A folder is a row, and an object names its folder.** `folders` is a PERSISTED collection,
`Folder { id, name, parent, kind }` (`pult_schema::types::folder`), and every pooled object
carries `folder: Option<Uuid>`. So renaming a folder or moving it under another is one
write, however much is in it, and folders nest. A path written on each object ("Act 1 /
Scares") was the other answer and was declined: a rename would rewrite every member. Adding
the field is free — `add_missing_columns`, an `Option`, no `SCHEMA_GENERATION` bump — and
the TypeScript side is `folder?: string | null` (`#[ts(optional = nullable)]`) so no page that
creates an object had to change.

**A folder holds one kind.** `kind` is the browser registry's name for it (`"timeline"`,
`"preset"`), so a pool is only ever offered its own folders. A folder whose parent is gone,
or whose parents loop, draws at the top; an object whose folder is gone draws at the top
level. Nothing is lost from view because its folder was, and nothing cascades.

**Deleting a folder deletes nothing in it.** Its objects and its folders move up to its
parent, then it goes, all in one gesture, so one Ctrl-Z puts it back full. Throwing a scare
away because its folder was tidied up is not a thing a console should do.

**Which kinds.** Every registered kind whose rows are a show collection says so with
`table` on its `registerKind`, and that is the whole of what makes it fileable: the shared
context menu grows *Move to folder…*, and `stores/folders.ts` writes the row's `folder`
through it. Nothing lists the kinds. Today that is groups, presets, sequences, timelines,
flows, variables, surfaces, speaker zones and effect templates. Cues are not — a cue's place
is its sequence's order — and neither are a timeline's clips, events, takes and flashes,
which live inside it. Layouts and sheets carry the field but are not registered kinds, so
nothing files them yet.

**How a pool draws them.** `components/objects/Foldered.svelte` takes the panel's own way of
drawing an object as a snippet and decides only where each goes: collapsible groups, then
the objects in no folder, laid out `wrap`, `grid` or `column` to match the panel. A folder
header is an object of its own kind (`kinds/folders.kind.ts`): a tap opens or closes it,
remembered per browser in `localStorage`; right-click or a long-press opens the one context
menu with Rename, New folder inside, Move to folder… and Delete; dropping an object of the
pool's kind on a header files it, dropping it on the pool outside every folder takes it out,
and dragging a header onto another nests it. The Show lock hides all of the editing and
leaves the opening and closing. What is not a card — a flow in its list, a variable, a
sequence's executor — gets the card's menu and drag from `objectHandle.ts`. The executor
bank scrolls sideways, so there folders are a filter in its header rather than sections; a
narrow timeline list is a `<select>` with an option group per folder. ⌘K finds an object by
its folder's path as well as its name.

```
cd frontend && npx vitest run src/lib/folders.test.ts   # the tree, the moves, the delete

### 88. A tablet can listen to a timeline, and still plays nothing

Asked for at the gig (2026-10-26): the tablet in the maze, hearing the song while somebody
programs to it. Decided as a **monitor**: a page listens to what a timeline is playing,
in step with the playhead it draws. It is never a show output and never a clock, so
"a tablet plays nothing" still holds for the show. Turned on and off per tab with a
level, kept per browser beside the view settings (`stores/monitor.ts`).

**Rendered from the show, not tapped from the device.** A timeline's position is
arithmetic over its SYNCED anchor, and every station holds every asset (`assets::mirror`),
so any station can work out the sound at any show millisecond. `infra/audio/monitor.rs`
does it with the same `pult_audio::Mixer` the callback runs, every clip routed to a
stereo pair, a lead (`LEAD_MS`, 250 ms) ahead of the show clock, in 50 ms chunks. That
answers three of the questions at once:
- **The callback is not touched.** It never locks, allocates or frees. A monitor ring
  read out of it would have been the first thing in it that could.
- **A page listens to its own station.** No socket has to reach the station holding the
  loudspeakers, which the wing has to do and this does not.
- **It hears every clip**, including the ones sent to a node's loudspeaker. A tap on this
  station's device would have missed those.

**PCM, `i16`, 48 kHz stereo, on `/ws/monitor`.** That is about 1.5 Mbit/s per listening
tab, which a venue LAN does not notice. A browser decodes it with a `DataView` and nothing
else. Opus would be a tenth of the size, but it needs an encoder in this build and
WebCodecs in the page, and Safari on an older iPad has neither. The format
(`pult_audio::monitor`, read again by `frontend/src/lib/monitor.ts`) is a header, the show
millisecond of the first frame, and the samples. It is a socket of its own because the
chunks are binary and come twenty a second, and the show socket carries JSON that the
page parses on its main thread. It sits under `/ws` so the dev proxy carries it with
nothing added.

**In sync by placing, never by steering.** Each chunk is played at
`now + (at_ms − consoleNow())` on the page's audio clock. A chunk within 20 ms of where the
last one ended is laid end to end with it, so clock-estimate wobble never clicks.
Anything further off is a locate and goes where it belongs. A chunk whose moment has
passed is dropped. With no clock estimate yet, the page plays nothing and says so. Nothing
the page does reaches the show.

**Asked for, never published.** With nobody listening, nothing is rendered. A page that
goes takes its receiver with it, and the next chunk sent to it finds that out. A page
that falls a second behind has chunks dropped rather than queued. A file a monitor cannot
get is tried once per listener, or a missing asset would be fetched twenty times a second.

**And a monitor never waits on a file.** The loop it renders on is the one that runs the
chase, the anchor writes and the node streams, so a tablet starting to listen mid-show
must not stall the station playing it, not even once. A clip whose file is not decoded
here is fetched and decoded on a task of its own, into the cache the station plays from,
and left out of the chunks until it is there. Meanwhile the chunks carry a *loading*
flag and the chip says so. Rendering a chunk is not `async` at all, which is how that
stays true.

**A tap starts the sound.** Browsers start an `AudioContext` only from a gesture, and
Safari strictly so. A page that was listening when it reloaded is therefore *armed*: the
chip is dashed and the next tap carries on.

What is unverified: none of it has been heard on a tablet, on Safari, or across the venue
LAN, and a correction the audio chase makes inside the lead is heard up to 250 ms late.

```
cargo test -p pult-audio monitor                        # the codec, and what is due when
cargo test -p pult-backend --lib a_listening_page       # rendered ahead, silent when stopped, forgotten when gone
cd frontend && npx vitest run src/lib/monitor.test.ts   # read back, and placed
```

### 89. A stream follows its node, and may go down every path

A V0 node stands Wi-Fi by beside its cable (OpenHaunt D38) and says where it is on the
retained `openhaunt/<sn>/net`, the path it prefers first, within a second of a path
coming or going. mDNS took two to four seconds to say the same, and the console acted on
it by stopping the stream and starting a new one.

**A move is the same session sent somewhere else.** `StreamMessage::Retarget` changes
where the thread sends its packets: same ssrc, same mapping, no `stop` and no new
`start`, because the node listens on the stream's port on every path. Only what the node
was told in `start` (port, rate, channels) changing is a new session. The directory
carries `net` (`DeviceEntry::addresses`, falling back to mDNS's `ip` for firmware that
does not say), and the audio manager follows it the moment the directory moves rather
than at its once-a-second pass.

**Redundant is the node's own fixture's.** `redundant_stream` on its OpenHaunt address,
off unless asked for, because it costs the stream's airtime on Wi-Fi the whole time
(about 1.6 Mbit/s for 48 kHz stereo). On, every packet goes to every address in `net`
and the node keeps whichever copy comes first. On the address for the reason a strip's
mode is: it is where the bytes go. A checkbox under the node in the Devices panel, an
ordinary edit that Ctrl-Z takes back. The device manager watches `fixtures/*/address`
for it, not `fixtures/**`, which a sensor's reading writes under many times a second.

#### Traps

- **A `stop` names no session.** The old streamer's `stop` was published after its
  successor's `start` and stopped the new stream until the next re-announce. A replaced
  streamer is now waited for, `stop` said, before the next one starts; and MQTT
  publishes go out of one queue, since a task per publish could reorder any two of them.
- **A node on the broker was nowhere without a browse.** A restarted leader whose mDNS
  never found an adopted node again had it on its broker and its timeline running, and
  streamed nothing: the audio side and the output connector read the directory, and the
  directory was mDNS's. Now `status online` from an adopted serial makes an entry,
  addressed by `net` and filled in by `/api/v1/info` on the protocol's port 80, with no
  address until the node says one. It never re-types the node's fixture (that waits
  for a TXT record), and a resolve takes the entry over.

```
cargo test -p pult-backend --lib infra::audio::nodes   # move, redundant, fallback, ordering
cargo test -p pult-backend --lib devices               # `net`, the flag, and a node no browse found
```

### 90. The wing's Store is the screen's, EDIT asks what, and a sequence can go around

Asked for after the gig (2026-10-27), as three checks: do STORE and UPDATE on the wing do
what the top bar does; can EDIT and a control open what is on it; can Go wrap. None did
— the third not at all, the second not at all, and the first only by imitation.

**Update and Store are written once, on the station.** `infra/storing.rs`, behind the
`programmer.update` and `programmer.store` RPCs. Before this there were four copies: the
page's `updateDriven`/`updateEdit`, the Store dialog's own writes, `wing_control`'s Rust
port of both, and the command-line plugin's. They had parted already: the page's Update
was two Ctrl-Zs and the wing's one; the wing's Store onto a key without a page knew
nothing about cue only, where a new cue goes, or a per-row fade; the command line kept
the programmer where the others cleared it after Update. Now the top bar, the Store
dialog, the wing and the command line call the same function, and each act is **one
gesture under the caller's name, the programmer's clearing included**. The station
rather than the page, because the wing has run there since `d5f4661` and a
desk with no screen has to be able to store. A plugin's call carries the operator its
command is running for (`LocalRpcDeps::acting_for`), so `store sequence 1 cue 4` typed
on the wing is still that operator's to take back. The command line keeps the programmer
after a store, as it always did; nothing else does unless asked.

**One change of behavior came with it.** A fade, delay or curve typed on a row of the
Store dialog now applies to an existing cue as well as a new one. Only rows somebody
typed into are sent; every other capture keeps what the cue had, which is the rule the
whole module rests on — the programmer holds values and never timing.

**The Store dialog takes its target from the wing.** The page tells the station the
dialog is open (`WingContext::storing`); while it is, a playback key — an executor key, an
X key, a key that goes a sequence — answers `WingAsk::StoreTarget` instead of doing what
it does, and blinks to say so, the way STORE on the wing already made them blink. So STORE
on the screen and then a key on the wing, and STORE on the wing and then a key, open the
same dialog on the same sequence. A control with nothing on it gets the new sequence bound
to it, now by the station in the same gesture as the store.

**EDIT, then a key or a fader, asks what to edit.** `WingAsk::Edit` carries the control,
its sequence and the cue on it: a Go-to-cue key's own cue, else the sequence's active
cue, else the one its Go takes next. The page (`wing/WingEdit.svelte`, beside the Store
dialog in the top bar) offers three: *the cue* (loaded and taken, `beginEdit`, and the
wing's UPDATE writes it back), *the sequence* (its name and the Inspector's settings) and
*what it does* (the binding editor LEARN opens, now `wing/BindingEditor.svelte`, shared).
A control with no sequence opens straight on the last. EDIT blinks while it waits, a
second press takes it back, and the keypad and verbs stay themselves so ESC still leaves.
It needs a page showing the wing and says so without one.

**A sequence can go around.** `Sequence::wrap`, PERSISTED and `Option<bool>` so no show
needs anything filled in. Go on the last cue takes the first, re-anchored like any Go;
Go back on the first takes the last; from off, Go back still does nothing. The jump from
last to first is an ordinary jump back, so what only later cues capture is let go — no
new playback rule. Set in the sequence Inspector (*At the end: Stay / Go around*).

What is unverified: none of it has been pressed on the wing itself, so which MA key code
EDIT arrives as is read from the map (`"EDIT"`) and not seen.

```
cargo test -p pult-backend --lib storing             # the arithmetic: driving, merge, cue only, numbers
cargo test -p pult-backend --test counts a_store     # Update over three cues and a cue-only store, one undo each
cargo test -p pult-backend --test plugins            # the command line's store through the RPC
cargo test -p pult-schema --lib sequence             # going around
```

### 91. The ruler moves the playhead, and a clip repeats a number of times

Asked for after the gig (2026-10-27).

**A click in the lanes no longer locates.** It was how a canvas got the keys — Space for
play — and the playhead jumped to wherever that click landed, losing the place. A click
on nothing still gives the Inspector back to the timeline; only the ruler, where the
playhead is dragged, moves it. The arrow keys and the transport are unchanged.

**A clip plays a number of times, never for ever.** `AudioClip::looped` is gone and
`AudioClip::repeats` is a count, one by default, zero and a row from before read as one
(`times()`; `timesOf` in `waveform.ts`). A clip that went round for as long as the
timeline ran had no end, so nothing could be programmed against it and it drew to the
edge of the timeline whatever it held. A bed that has to go on is the *timeline* going
round (`AtEnd::Loop`), which takes its cues round with it. A repeated clip is its region
back to back: it draws as long as that, a dashed line at each time round and `×N` on its
name, fades into the first time round and out of the last (`Placement::at`), and the back
edge only trims a clip that plays once — a repeated one is trimmed in the Inspector.

**A node holds one time round.** A clip that plays more than once is bounced as one
region with no fades, played with `loop`, and stopped at the end of its last time round
by the 25 ms node schedule, which is what stops anything no longer wanted. So on a node a
repeated clip loses its fades; one that plays once keeps them.

A show whose clips were set to go round opens with each playing once.

```
cargo test -p pult-audio mix                   # times round, and the fades at either end
cargo test -p pult-backend --lib infra::audio  # where a repeated clip is over on a node
cd frontend && npx vitest run src/lib/waveform.test.ts
```

### 92. A show comes up the way it was left, and a zone is mapped before its station is on

Asked for at the gig (2026-10-27), five things at once.

**Three "Main" zones, and why.** Dropping a file on a timeline makes a stereo "Main" when
the show has no zone. It decided that with `get(zones)`, and `get()` on a store nobody
is subscribed to answers its initial empty list — so every drop made another one.
`firstDestination` asks the station now. The trap is the one `programmer.ts` already
names; it bit again because the store looked subscribed.

**The Inspector in Setup.** Setup covers the workspace, so a zone picked in Setup → Audio
had nowhere to be edited or deleted. The audio page docks an Inspector beside the matrix
while a zone is the subject — the timeline panel's move — and the zone's own inspector
has *Delete zone…*, which says how many clips go there before it deletes.

**One matrix, every station, as Dante Controller lays it out.** A zone is a row, every
station in the show is a block of columns, and the picker of whose channels to show is
gone. A side is set on its own and goes to any number of outputs:
`SpeakerZone::channels` is per station a list of outputs *per zone channel*
(`Outputs`), so a stereo bed on all eight Dante channels is left on 1, 3, 5, 7 and right
on 2, 4, 6, 8, and a click goes round off, L, R, off (`toggleChannel`). The mixer's
`route_sides` applies the same three rules per side. **A show from before reads**:
`Outputs` deserializes a bare number as a list of one, in its *type* — the SQLite path
parses a column by its type and `unwrap`s, so a field attribute would have been skipped
and every old show would have stopped opening. A zone is mapped on a station when every
side goes somewhere (`mapped_on`).

**A station and a node are remembered while they are off.** `station_audio` is PERSISTED
now and carries the hostname, so it is also the show's list of stations it has seen:
the matrix and the Stations panel list one that is off, its zones can be mapped, and
*Forget…* in its column header deletes the row and its mappings in one gesture, after
saying which zones lose one. A node the show is patched to is put in the device list at
start, offline, from the fixtures (`DeviceManager::remember_patched`) — it used to be
only what a browse had found since start, so after a restart an off node was nowhere and
its strip's heads were not listed under it. Heard on the broker it is reached as one
never seen. *Forget* on a node asks first and lists every fixture that goes with it.

**Default state.** `Show::default_state` holds the sequences on and their cues, masters
not at full, and the timelines running — never the programmer. *Save as default state*,
*Go to default state* and *Clear* are in the Show menu (`defaultState.*` RPCs,
`infra/default_state.rs`). Going to it takes each named cue again, turns every other
sequence off, sets every master, plays each named timeline from its beginning and stops
the rest. **It comes up by itself only where nobody is handing a show over**: on the
station with no remembered leader to go back to (`sessions.toml`), once it leads, after
twenty seconds — past the ten in which a stand-in hands the lead back — and only if
nothing is running by then. Saving and clearing are one Ctrl-Z; going to it is not,
because a Go is not.

The Pi was off the network when this was built, and the new `channels` shape is one an
older station cannot read: deploy the Pi before it rejoins.

```
cargo test -p pult-schema --lib zone                 # sides, many outputs, and an old map
cargo test -p pult-audio mix                         # a side on every output it lists
cargo test -p pult-backend --test default_state      # saved, scattered, put back
cargo test -p pult-backend --lib a_patched_node      # listed offline after a restart
cd frontend && npx vitest run src/lib/zones.test.ts
```

### 93. A value comes out of a cue, and the light lets go of it

Asked at the gig (2026-10-27): how is a value taken out of a cue? Only by loading the
cue into the programmer, taking the entry out there and Updating, which replaces — or a
Store with *Replace* and the rest ticked. Two direct ways now, both one write of the
cue's `captures`, so one Ctrl-Z:

- **The sheet, with the cue in view.** The strip under a picked cell has *Remove from
  cue* and *Remove fixture from cue*, beside the timing it already edited.
- **The cue's Inspector**, opened from the *Caps* count in the cue list: every capture as
  a row — fixture, parameter, value, its own timing — with ✕ per row and *Remove N from
  cue* for the ticked ones.

**And the light follows.** `repoint_edited_captures` reached only a fade whose capture
still existed, so a value taken out of the cue on stage held the light where it was
until the next Go. `Playback::release_dropped_captures` lets it go: an earlier cue of the
same sequence that tracks the key is `start_new_captures`' to restart, another live
sequence that captures it takes it over the way a Go would, and otherwise it goes home
over `home_fade_ms`. A cue deleted whole is not this case and is left as it was.

Found while answering: "Lampe Puls" did nothing because its cues had been re-stored with
only a color in them, over a lamp whose intensity came from another sequence at 0–3%.
Not a defect; the sheet with the cue in view would have shown it.

```
cargo test -p pult-backend --lib a_value_taken_out_of_the_standing_cue
```

### 94. Two wires into one input, and a flow you can watch

Asked at the gig (2026-10-27): a button should set off the same scare as the PIR, and
the editor would not draw a second wire into the gate's input. The station had always
read several edges into one port as an *or* (`FlowGraph::upstream`); only `canConnect`
in `flow.ts` refused, with a comment from before that was settled. It now refuses only
the very same wire twice.

**A pulse flashes; a state stays lit.** `FlowNode::active` lit pulse nodes too, and a
pulse's light lasted until the next pass — which came with the next input, so an action
could look live for minutes. `active` is now levels that are true and delays counting;
every node a pulse went through gets `pulsed_at` (SYNCED, console ms), and the editor
flashes it once. Not `last_fired_at`: a button's is the press the engine reads, and
writing it from the engine would press it again.

**Live values on the nodes.** Each node says what it reads or holds in its header: a
source its device's `sensed_values` or its variable, a gate open or shut, logic true or
false, a condition whether its input is on, a delay that it counts, an action what its
target is doing (a variable's value, a timeline running, a sequence's cue). Read from the
station's own answers — `active` of what feeds a port — never worked out again here.

And dragging on the canvas no longer selects the labels underneath.

```
cargo test -p pult-backend --lib model::flows
cd frontend && npx vitest run src/lib/flow.test.ts
```

### 95. A peer's write stays written, a restarted leader keeps its show, and every channel is a parameter

Found at the gig (2026-10-27): a node renamed from the audio laptop came back with its
old name, and a flow pointed at the online node went back to the offline one. Both
changes had reached the Mini; neither was on its disk.

**A live write from a peer was logged as sequence 0.** `apply_synced` built the
operation with `seq: 0`, and the oplog is keyed by `(node_id, seq)` and replaces, so
every live write from one peer overwrote the one before. The rename lasted until the
laptop's next `stations` row two seconds later. Only the operations a catch-up replayed
were logged right. The seq is now the writer's own entry in the clock it wrote under,
which is what `log_local_write` stamped it with over there. Probably also behind the
Pi's drift on 2026-10-25.

**And a restarted leader took a follower's whole show.** `catch_up` sent a fresh station
the other side's snapshot, which was right for a follower and wrong for the leader: the
Pi, standing in, handed the Mini its copy, and the Pi had never been linked to the
laptop, so the rename was not in it. Now the station a restarted leader was following
(`Watched::lost_leader`, set in `elect_leader`) sends `ReplayThenRunning`: every operation
the leader has not seen, however many (`every_operation_since`), then `RunningState`,
the SYNCED half of a show, laid over the leader's own (`running_state_over`). The
leader's file stays the show. A restarted *follower* still takes the leader's whole show.
Decided by the surviving side, because a station that has just started answers "I
lead" whatever it did before. Protocol 11.

Flows were never the problem: a source holds a fixture id. Both nodes being called
"Node V0 …" just hid which one it was.

**Two channels, two parameters.** The Martin Atomic 3000 from the GDTF Share has
`StrobeDuration` and `StrobeRate`; both mapped to `Strobe`, the type declared one
parameter, and the rate went out on both channels. `StrobeDuration` is its own name now,
and `crowded_out` in `interop/gdtf` is the general rule: where two attributes in one mode
would share a key, whichever reached it first in the file keeps it and the other is
`Named`. Color channels are exempt. A stored `.gdtf` takes the fix by importing it again,
which replaces the type in place.

```
cargo test -p pult-backend --lib infra::sync
cargo test -p pult-backend --lib engine::tests::what_is_running
cargo test -p pult-backend --lib interop::gdtf
```

### 96. The leader passes writes on

Found at the gig (2026-10-27), an hour after task 95: the audio laptop sent value 111
on channel 101 at sACN priority 80, where the Mini and the Pi sent 0. The Atomic 3000
had been set in the programmer from the Mini and cleared at the wing, which is the
Pi, and the laptop had never heard of the clear.

**A session is a star, and the sync code assumed a mesh.** A follower dials the leader;
two followers are linked only if one happens to dial the other, and at the gig none
did. A write goes to the stations its maker is linked to, and the comment on
`LogLines` said why nothing relayed: "every station is connected to every other". So
the wing's writes never reached the laptop, and the laptop's never reached the Pi —
which is also why the Pi's copy of the show lacked the rename task 95 was about.

`SyncCommand::Relay`: every `SyncedBroadcast` and `OperationBatch` a station receives
goes to its manager, and the leader passes it on to every peer but the one it came from
and the one that made it. Where two followers *are* linked, the second copy is dropped
by `accepts` as already seen, since its clock is the one the first left at that path.
**And a write is filed under the station that made it**, the message's own `node_id`,
never the link's peer — which, once writes are passed on, is often the leader that only
forwarded it, and would have given every forwarded write the leader's id and the
writer's sequence number.

Log lines are still not passed on: a follower's lines reach the stations linked to it.

One consequence for deploys, worth keeping: since task 95 a restarted leader takes
SYNCED collections whole from the station that was following it, the programmer
included. A follower that has drifted hands its drift to the leader. With writes
passed on that should no longer happen, but a station known to hold a stale programmer
is restarted *before* the leader, not after.

```
cargo test -p pult-backend --lib infra::sync::tests::a_write_at_one_follower
```

### 97. An OctoBanger prop moves onto the nodes

The Heinz Horror Garten's props were built on OctoBangers: an eight-channel Arduino
controller from ButtonBanger (2017) with a trigger input, eight TTL outputs and a serial
MP3 board, programmed from a Windows app that saves one controller as an `.OBC`. Moving
a prop onto OpenHaunt nodes meant programming its sequence again by hand. Now the file is
read, and the prop comes over as what the Garden's own scares already were (task 85).

**An `.OBC` is the app's objects saved with .NET's BinaryFormatter.** The format is
Microsoft's published `[MS-NRBF]`, and `crates/pult-octobanger` reads its records into a
flat tree of class names and values. It never instantiates anything, which is the
difference between reading one of these files and the deserializer that gave
BinaryFormatter its name. A pure crate, in the shape of `pult-gdtf`: `serde`, `zip`,
`thiserror`, and no pult crate. Every count is checked against the bytes left before
anything is allocated, and nesting stops at 64.

**What the numbers mean comes from the firmware and the app's own metadata, not from
reading the bytes.** The first reading of Donkey guessed three enums wrong. The app's
enums are in its assembly's metadata (the string literals are obfuscated, the enum
definitions are not), and `OctoBanger_TTL.ino` ships beside it. From those:

- **A frame is 50 ms, fixed**, and never in a file. The app keeps a byte per frame, with
  bit *n* as channel *n + 1*. *Timing offset* corrects clone Arduinos whose clock runs
  slow, so the intended frame is 50 ms either way and the field is ignored.
- **Only frames that start at or before `_endMS` play.** The buffer is 6000 bytes
  whatever the sequence, and Schaltschrank has five frames left past its end by an
  earlier edit. Every output goes off at the end (`set_ambient_out`), not at the end of
  a frame that lies past it.
- **`_hiOut` is the app's *Active Low* column**, which the firmware applies at the pin.
  It is about the Arduino's relay board, not the show: the sequence's bit still means
  on. Kotzender's pump and cylinder have it; the import says so and carries nothing.
- **`TriggerAmbientLevel` names the level the input rests at**, so it reads backwards:
  `Low` is "a PIR or + trigger", which fires going high, and `Hi` is a contact to ground
  on a pull-up, which fires going low. The flow's edge defaults from it and can be
  changed, for a sensor wired the other way on the node.
- **Ambient + Scare**: the ambient file loops. A trigger stops it and plays the scare,
  and the end of the sequence **cuts the scare off** (`PlayAmbient` sends a stop first)
  and starts the ambient again from the beginning. `_delayEndSecs` is a cold period
  after that. `_mediaDelay` held the outputs back for the MP3 board's slow start; here
  sound and outputs start together.

**What a prop becomes.** A timeline named after it:
- a recording with one row per channel that is ever on, written as change points and
  replayed stepwise, which is what twenty frames a second is;
- the scare's sound as a clip, cut at the sequence's end;
- an event at 0 that stops the ambience and one at the end that plays it;
- an end at `_endMS` plus the reset delay.

The ambience, where there is one, is a second timeline that loops at its file's length.
The prop's trigger is a flow: the input's edge and a *Trigger* button, both playing the
scare with *Ignore if running*. **The lockout is the scare timeline still running with
nothing on it**, so no variable is needed. Because the scare stops the ambience with its
own first event rather than the flow doing it, a trigger during the cold period does
nothing at all.

**A channel nobody assigned goes to a placeholder**: a fixture whose type is one switch
on a port, so it has no DMX byte and reaches no wire. Nothing in the sequence is lost —
unless the channel is **discarded**, which is for a device that is not coming over at
all: no placeholder and no row on the recording.
**The controller's name is its identity.** Every row is a v5 of the name and what the
row is, so importing the prop again, with a channel now on a node, rewrites the last
import rather than doubling it. A placeholder no longer used is listed under *missing*
and never deleted, the rule MVR follows.

**Two requests, because somebody has to answer in between.**
`POST /api/import/obc/read` takes an `.OBC` or a project archive and describes it: the
channels and when each is on, the Arduino pins, the sounds the archive carries, how
long they are and whether they are silent. `POST /api/import/obc?mapping=` takes the
same bytes again with the answer. Nothing waits on the station between the two, so a
dialog closed half way leaves nothing behind. The plan is a pure function and is written
through `apply.rs`, so an import is one Ctrl-Z. A sound the archive did not carry is
uploaded to the asset store by the dialog and named in the mapping.

**An archive's sounds are found by the names the controller gives them**: beside the
controller first, then anywhere in the archive, case-insensitively, with `__MACOSX`
ignored. Two of the five Garden props carry the same 5.17 s ambient MP3, which peaks at
−72 dBFS: a file put there because the MP3 board needs one in that slot. So
`audio::decode::survey` decodes **without keeping the samples** (Kotzender's 15-minute
loop would otherwise be 300 MB of f32), and an ambient under −60 dBFS is left unticked
in the dialog.

The dialog is the import button in the timeline list. *Fill from node* gives the next
unassigned channels a node's outputs in order, which is how an eight-channel prop goes
onto two four-relay V0s. **The trigger-out pin is not imported**, and the dialog says
so: OctoBanger used it to chain props, and the file does not say which prop came next.

The corpus is `testdata/octobanger/`: the app's own sample project and five Garden props
(Donkey, Air Whips, Aussenszenerie, Kotzender, Schaltschrank). It holds the `.OBC`s only;
the tests need the sounds' names, not the sounds.

### What is not done

- **The *Document* format.** The app's `SerializedFormat` enum has one beside *Binary*.
  Nobody has sent a file saved that way, so it is refused by name rather than guessed at.
- **Custom pin maps** read as `Other`: the file does not say which pins they were.
- **Nothing has been pointed at a real prop yet.** The Active Low note says to check the
  relay the first time it fires, and that is the check.

```
cargo test -p pult-octobanger                          # the format, against six real files
cargo test -p pult-backend --lib octobanger            # what a prop becomes, and the two routes
cd frontend && npx vitest run src/lib/octobanger.test.ts
```

### 98. Blind

Asked for at the Heinz Horror Garten (2026-10-29): program a look with the screens
showing it and the room seeing nothing, and switch it from the command wing's BLIND key.

**One for the show, because there is one programmer.** `Show::blind` is SYNCED, so every
station, page and the wing agree, and not PERSISTED, so a show never opens blind with a
programmer nobody remembers filling. The roadmap's question — a second programmer buffer
or a flag — was answered *a flag*: being blind is a fact about whether the programmer
reaches the output, not about who is looking. Blind per operator would need a buffer per
operator and is not this.

**Blind is the stage reading an empty programmer, in one place.**
`engine::programmer_on_stage` answers the programmer or nothing, and everything that asks
what a lamp is doing reads it: the playback pass (so fades and effects under a key the
programmer holds run as though it held nothing), the push to the connectors, a *Watch*
node, and `__set_home`. `parameter.value` asks `infra::blind::is_blind` the same
question. What the programmer *is* is read as always — Store, Update, `__by` and a take
recorded from the programmer — so a cue stored blind holds exactly what was set.
`"show"` joined `OUTPUT_COLLECTIONS`, or switching blind would wait for the next show
change to reach the lamps.

**The screens are not on that path at all.** The rig, the plan and the Fixtures sheet
evaluate in the browser with the programmer over playback, exactly as before, and carry a
**BLIND** strip saying the picture is the programmer and the stage is playback. Switching
blind off puts the programmer on stage, the way every other desk does.

**Switching it is unattributed**, through `programmer.blind` (`infra/blind.rs`), which the
top bar's Blind button and the wing's BLIND key both run. An attributed write would be one
Ctrl-Z away, and an operator undoing a programmer change would switch blind off on the way
past and put the whole programmer on stage; the test checks that undo reaches the
operator's own change and leaves the show blind. The wing's BLIND light blinks while
blind, because a desk left blind ignores its operator.

```
cargo test -p pult-backend --lib a_blind     # the lamps, the push, and Ctrl-Z
```

### 99. A phone is a console, and a light can be its own switch

Asked for on 2026-10-29: the console on a phone, where most panels ran off the screen,
and a surface whose variable readout can be pressed, so a flag that is its own switch is
one tile rather than a light beside a button.

**A phone shows one panel at a time, from the same layout.** Under 720 px
(`stores/viewport.ts`, the same figure as every `@media` breakpoint) `Workspace` draws
`CompactWorkspace`: every panel in the tree, in its order, as a strip of tabs above the
one picked, which fills the rest. (It was along the bottom first, under the thumb; above
is where a tile's tabs are, and where the user looked for them.) Nothing is written — the layout is the show's and
is the desk's tiles again on a wider screen — and `openPanel` brings a panel to the front
there, so the picker's *go to* and `revealPanel` work on a phone. Its own store rather
than `maximized`, which is a desk's moment of needing room.

**The top bar wraps rather than scrolls**, because its menus hang out of it and a
scrolling box clips them. Two rows: what is open and who is here, then the verbs and the
tools; the words go and the icons stay. Dialogs bigger than a question take the whole
screen, and Setup's sections become a strip across the top.

**A panel that lays out columns asks its own width**, with a container query, never the
screen's: a thin tile on a desk is the same problem as a phone. Flows put the list above
the board, Paperwork stacks sheets, page and block, and Network reads a service as its
name over its interface. A table wider than the screen scrolls inside the panel.

**A readout can be pressed.** `TileTarget::VariableReadout::press` is an
`Option<VariableOp>` (`serde(default)`, so a surface written before it only shows);
pressing goes through `pressTarget` and the wing's `press` exactly as a setter does. The
Garden's *Open* is the worked example: one tile, green or red, that toggles.

**A playback fader moves only when its cap is dragged**, on a phone and on a desk. A
native range jumps to wherever it is touched, so a thumb scrolling past a row of
executors set their levels on the way. `PlaybackFader.svelte` gives the track no input
at all — a touch on it scrolls — and the cap moves *by* the drag rather than *to* the
pointer, so grabbing it changes nothing by itself.

**And a station with no wing says so without a toast.** `wing.map` is asked by every page
on connecting, and answered an error where no wing is plugged in, which `client.onError`
turned into a toast on every page that station served. It answers `null` now; the acts
(`wing.claim` and the rest) still refuse.

```
cd frontend && npx vitest run src/lib/surface.test.ts
cargo test -p pult-schema surface
```

### 100. A fixture answers to its number, and a timeline says how long is left

Asked for on 2026-10-29: fixture ids an operator chooses, used when selecting from the
wing and shown in the Fixtures panel, and a surface's timeline tile that counts down and
draws how far through it is.

**`fixture 3` is the fixture numbered 3, never the third row.** The number was already
there — `Fixture::fixture_number`, MVR's `FixtureID`, filled by an import and by nothing
else — and the command line (which the wing types into) counted rows of the patch
instead, so deleting one fixture renumbered every one after it. `command_line_core::numbered`
is the rule now: a range is whichever numbers exist in it, gaps included, in number
order. **Two fixtures may share a number**, as MVR allows; `fixture 5` takes both and the
sheet colors the number. A fixture with no number answers to nothing, and the command line
says *no fixture is numbered 7* rather than picking something else.

**The station numbers a fixture patched without one**, in `resolve_verbs` beside the path
verbs: `["fixtures", "__create"]` with a null `fixture_number` gets
`next_fixture_number` — one past the highest, so a gap left on purpose stays one. Every
way in — the patch dialog, the editor, a node adopted, an import, a demo, a plugin — goes
through there, and resolving it before the oplog means a peer receives the number rather
than counting for itself. A show from before has fixtures with none: the sheet offers
*Number N unnumbered* once, in patch order on from the highest, as one gesture. A
re-import keeps the number a fixture had where the file carries none (MVR and OctoBanger),
because the file winning would otherwise clear what the wing selects by.

**The Fixtures panel lists by number** with the whole rig showing (the selection keeps its
own order), and the number is edited where it is shown: a double-click, behind the Show
lock. Blank clears it.

**A timeline tile counts down where the timeline finishes.** The length is the end where
it stops at one and, where it has none, the content end the lanes already draw a new end
at — last event, marker or sound (`timelineLength` in `surface.ts`). A clip playing to
the end of its file needs the file's length, which a page knows only from its peaks, so
the tile fetches them and shows **no countdown until it has every one** rather than a
figure that jumps when the waveform lands. A loop is never done: it shows where it is in
the lap, as before, and no bar. The countdown rounds up, so it reads 0:00 only at the end.

```
cargo test -p pult-backend --lib a_fixture_patched_without_a_number
cd plugins && cargo test -p command-line-core numbers
cd frontend && npx vitest run src/lib/fixtureNumbers.test.ts src/lib/surface.test.ts
```

### 101. A node's ports have names, kept on the node and in the show

Asked for on 2026-11-01: inputs and outputs named "Ausgang PIR", "LED Streifen Tor",
"Relay Horn", on the node's own page and in its API, and shown and edited here, stored
on the node.

**A label is not a name.** A port's `name` in `/info` is the module's word ("Sensor 1"),
and the console already uses it as identity: `fixture_type_id` hashes it and an unclassed
port's key is `Named:<name>`. A user's name in that field would orphan every cue patched
against the port. So the node serves `ports[].label` and `heads[].label` beside it, read
from the raw body (`NodeLabels::from_info`) the way `effects` is, and outside `hashed()`.
In the show a label is `Fixture::parameter_labels`, keyed by parameter key, and
`parameterName(fixture, kind)` in `patch.ts` is the word every place that shows a
parameter on a fixture now uses: the programmer, the sheet, held values, Store, cues, the
wing, timelines, layouts, surfaces and flows. A head's label is its fixture's name.

**Both sides keep the names, and the station keeps them the same**
(`infra/devices/names.rs`). `Fixture::agreed_names` is what the two last agreed on, and
`verdict` is the rule: a name that changed only in the show (renamed while the node was
off, or undone) is told to the node; one the node changed (its own page, a reset, another
module) is a `NameConflict` on the device, and nothing is written either way until
somebody picks in the Devices panel (`device.names`). With nothing agreed, a side that has
no name has no opinion. The node's own name follows the same rule now, so `config_for`
no longer sends `name` on every push: a node renamed on its page was overwritten before.
What was told is remembered per node (`names_told`), because firmware from before labels
takes the body, keeps nothing, and would be told again on every comparison.

**Adopt opens a dialog.** It asks for the node's, each head's and each port's name,
prefilled from what the node says, and, where a node the show is patched to is offline,
whether this one replaces it. Replacing moves `address.serial` on every fixture of the
old node and keeps their ids, so every cue, flow, group and layout drives the new one.
`device.compare` lists the ports the new node lacks, under the names they were given, and
the dialog warns but allows it. A strip keeps the id derived from the *old* serial, which
nothing looks up by derivation after adoption.

**`parameter_labels` is an `Option`, and that is for the showfile.** A non-`Option`
field is a column every existing row holds NULL in, which needs a generation bump and an
explicit upgrade for every show, during a haunt that was running on this build.

The simulator keeps names and labels, refuses a body with a label on a port it does not
have or one longer than 31 bytes, and re-advertises with a moved `desc`. **The firmware
side was not in `OpenHaunt/node` when this was built**; the contract is the one above:
`ports[].label`, `heads[].label`, and `POST /api/v1/config` taking
`{"labels": {"ports": {"4": "…"}, "heads": {"1": "…"}}}` as a partial merge, empty
clearing.

```
cargo test -p pult-backend --lib devices::
cargo test -p openhaunt-node-sim names_are_taken_whole
cd frontend && npx vitest run src/lib/nodeNames.test.ts
```

### 102. A decoded file is the station's, on its disk, and nothing waits for one

At HHG (2026-10-29) one seventy-minute mp3 was 1.5 GB of f32, over the 512 MB the
decoded-audio cache allowed. It pushed the other four files out and they pushed it out,
and every few seconds the manager decoded all five again: a whole core, with Play, Stop
and Locate queued behind it. 402b40d fixed the thrashing by pinning every file on a
timeline whatever it costs. That left two faults, and this task is both.

**Decoding was off the runtime but on the manager's loop.** `AudioCache::decode` ran
on `spawn_blocking`, and `reconcile_deck`, `reduce`, `detect` and the node paths all
*awaited* it. Each await stopped the one loop that steers the sound, answers Play and
Stop, chases timecode, feeds the monitors and streams to the nodes, for as long as the
decode took. That was seconds on every station start and every show open. Now
`AudioManager::decoded` never waits. The first ask starts a task (`load`, de-duplicated
by sha) and answers "not yet", and the clip carries `STILL_DECODING` as its fault,
because it really is silent until then. The file arriving comes back over
`Background::Decoded` and reconciles again. A timeline that is already running gets its
deck then, at `position_at(now)`, because the anchor is the show's and the sound is
what joins it. A deck's `built` signature counts its voices, so a file that arrives late
rebuilds the deck from the old one's cursor. The node stream signature gained the same
count. The waveform and beat detection now run on tasks of their own, reporting back
the same way. A file whose bytes nobody could supply is not the same as one that will
not decode. It is said on the row and fetched again no more than once a second, since a
monitor looks twenty times a second, and it is never added to `refused`. The monitor's
own loading set is gone; it asks the manager like everything else.

**The samples go to the disk and are mapped back in.** `decode::Disk` sits beside
`preferences.toml` (`decoded/`, or `PULT_DECODED_AUDIO`). Because it is derived from
the preferences path, a test that moved its preferences has moved this too. A file is
decoded *straight into* `<sha>.pcm`, packet by packet through a buffer, so the decode
takes megabytes of memory rather than the whole song. The file is a 64-byte header
(`PLDA`, version, channels, rate, sample count) followed by little-endian f32. It is
written under a name of its own, synced, and renamed into place, then mapped. f32
rather than i16 because a file played from the disk must be the same samples as one
played from memory: the test checks bit for bit. What this buys:

- A restart, a show reopen or a failover to a spare that played the file before costs
  a header read and an mmap. `fetch_and_decode` asks the disk *before* fetching the
  bytes, which may be a hundred megabytes across the link.
- The memory is the OS's to manage. Mapped pages are clean, so the machine drops them
  under pressure and reads them back. The heap budget counts only the heap. A mapped
  file no timeline has on it is let go at the next pin, since mapping it again costs
  nothing.
- The heap remains as the fallback, not a second design. A station with no config
  directory, or a full disk, falls back to the old `Vec` with a warning. A file
  that is not audio is refused once, never mistaken for a full disk and decoded a
  second time.

`[audio] decoded_cache_gb` caps the directory, 20 GB by default (about fourteen hours of
stereo). Pruning goes oldest first by mtime, which is touched on every open, and skips
anything pinned. On Unix, a file pruned while mapped goes on playing. The same pass
removes a `.partial` nobody has written to for an hour, which is what a station killed
halfway through a decode leaves: an hour, because another station may be decoding into
the same directory.

**The one new risk is a page fault on the audio thread**, and the manager guards
against it. A page the mixer reaches that is not resident is a disk read inside the
callback. Every 250 ms (`PREFETCH_EVERY`), and once before a deck is first handed
over, the manager asks `madvise(WILLNEED)` for the next four seconds of each playing
clip, at two points so a clip that loops or starts soon is covered. The call returns at
once and the OS reads in the background. Not measured yet against a cold disk on the
Mini or the Pi (`decoded-audio-cold-disk`, under *What is next*); if underruns show up, `mlock` on a window round the cursor is the next step, and
a streaming reader thread is not, because locate, loop and varispeed want random access.

`pult_audio::Samples` is `Arc<dyn AsRef<[f32]> + Send + Sync>`, so `pult-audio` still
owns no file. The System panel shows *From disk* beside *In memory*, and the "over"
warning now means a station that could not write its cache.

Not done here: `bounce_for`, which renders a clip's region for a node's flash, still
awaits its own `spawn_blocking` on the loop. That is a real stall only for a long
region going to a node, which flash makes unlikely.

```
cargo test -p pult-backend --lib infra::audio   # the disk, the fallback, nothing waiting
cd frontend && npx vitest run src/lib/audioCache.test.ts
```

## What is next

This document is the whole of the planning, again. The numbered tasks above are
finished work with the decisions and the traps recorded; the entries below are
what has not been started, each one carrying the questions it has to answer
before it can be built. That is the part worth keeping: an entry records what was
asked and what is true of the code today, so the questions do not get
re-discovered from scratch every time somebody picks the item up. When one is
built it becomes the next numbered task and leaves this list.

Verified against the code on 2026-09-05 unless an entry says otherwise.

### UI direction (2026-10-20)

The console's screens grew one panel at a time, and it shows: a text chip that says
*Edit* on 25 tiles, a `+` that drops a plain list of 39 names, a timeline that is a
web page of forms stacked under a waveform, and three different ideas of what a click
on an object does. After the Heinz Horror Garten build, the user went through the UI
and made these calls. Each one is the user's, with the reason given at the time.

**Decisions**

- **Timeline: lanes plus an inspector** (option A of four mocked). A list of timelines
  on the left, full-height lanes in the middle (markers, events, one lane per audio
  destination, one per recorded take), and on the right an inspector for whatever was
  clicked: a clip, an event, a marker, a take, or the timeline itself when nothing is
  selected. Why: the canvas is the page, and settings belong to the thing clicked,
  not to a scrolling column under it.
- **No edit mode.** `EditToggle` goes away. Edit affordances live in place, on the
  object, the way the user understands MA to work. *Each property decides* whether it
  is edited in place (a name, a number, a color) or needs a dialog with Save and
  Cancel (anything that rewrites structure in one act: a patch change, a mode change,
  a delete with children). Plus an optional console-wide **Show lock** in the top bar,
  which hides edit handles everywhere during a run. Why: per-tile locks are 25 small
  states nobody can read at a glance; show night needs one big one.
- **One interaction grammar, with a global Inspector panel.** Tap acts (recall, apply,
  Go, play). Select (⌘-click, or a corner dot on touch) makes an object the subject,
  and the **Inspector** panel edits it, whichever panel it lives in. Long-press or
  right-click opens one context menu with the same verbs everywhere (rename, color,
  duplicate, delete, store/update). Drag an object onto an object assigns. Drag
  sideways on a card sets its level, where it has one. ⌘K is a command palette.
  Objects are uniform **cards**: a name, a category color edge, a state line, and a
  progress bar where something is moving. Why: every pool, list and board then
  behaves as one system, without copying MA's swipe menus or command syntax.
- **Panels have a category color and their own icon.** Six categories (Program,
  Playback, Automation, Stage, System, Setup) each with one color; one Lucide icon
  per panel (ISC license). The `+` becomes a **categorized modal with search**, which
  lists open panels too, as "go to". Why: six colors stay readable, 39 would be noise.
- **Audio goes to speaker zones.** Named, colored zones are show data; each station
  maps a zone to its own device's channels, and names its devices and channels in
  Settings. A clip routes to a zone. Why: a clip naming channel numbers names one
  machine's sound card, and a spare Mac after a failover plays "channel 4" of its own.
- **A pixel strip is one multi-cell fixture** (the user chose this over a parent
  fixture owning hidden cell fixtures). Parameters exist per cell inside one fixture,
  and GDTF multi-instance fixtures (LED bars) use the same model.
- **American English everywhere** — UI, docs, comments, identifiers, schema fields and
  serialized enum values. Done as U1, below.

**Order**

1. **U1, spelling.** Done (2026-10-20): the-pult, both OpenHaunt repos and the gig notes.
   `colour` → `color`, `centre` → `center`, `catalogue` → `catalog` (`SceneObject::catalog`,
   `types::catalog`), `theatre` → `theater` (`--demo theater`), `metre` → `meter`,
   `grey` → `gray`, `-ise` → `-ize`, `travelled`, `labelled`, `modelled` and so on. Field
   and column names and enum values changed with them, so `SCHEMA_GENERATION` is 7. No
   serde aliases: a showfile is not a migration target. **Kept on purpose:** names
   other people own — ESP-IDF's `wear_levelling` component, vendor part descriptions
   inside the KiCad files ("centre tap"), third-party license texts, and the GDTF and
   MVR element names (already American). OpenHaunt port *display names* changed
   ("Strip color", "Color 2"); they are values, not field names, no V0 board has been
   flashed yet, and a node already running older firmware simply keeps saying
   "Strip colour" until it is updated.
2. **U2, the design foundation.** Done as task 79 (2026-10-20): categories, icons and
   colors in `PanelMeta`; the picker modal; ⌘K; the card component; the shared context
   menu; the Inspector panel; no edit mode, with the Show lock.
3. **U3, the timeline.** Done as task 80 (2026-10-20): lanes, the timeline's things as
   object kinds, the Inspector docked when there is no Inspector panel.
4. **U4, audio zones.** Done as task 81 (2026-10-20): `speaker_zones`, mapped per station
   on the zone row, node speakers as zone members, and Setup → Audio for the card, its
   channel names and the matrix.
5. **U5, multi-cell fixtures.** Done as task 82 (2026-10-21): a cell is part of the kind,
   a strip is one fixture, and a GDTF bar has its cells.

**Questions each step had to answer** (U2's are answered in task 79, U3's in task 80,
U4's in task 81, U5's in task 82)

- *U5.* The key: `(fixture, cell, parameter)` everywhere a `(fixture, parameter)` is
  today — `live_fades`, `live_effects`, `programmer_values`, captures, takes, the
  evaluator and `testdata/driven-values.json`, and the parameter key spelling. The
  selection syntax for cells (`strip 3 cells 1-20`, `.5` in MA). Spread over the
  cells of one fixture and over several multi-cell fixtures at once. How a fixture
  type says it repeats (GDTF `GeometryReference` is the reading to follow; the GDTF
  importer collapses those today). What `pixels::plan` becomes, and what a show with
  today's per-pixel fixtures does (`SCHEMA_GENERATION` again). Cost: evaluating per
  cell has to stay inside task 74's 1 ms for ten 1024-pixel strips.

### The order

Sections below are themes, not sequence. This list is the sequence, and it is the
one thing here meant to be rearranged. `→` names what has to exist first.

Reordered on 2026-09-02, into four phases with a reason each, rather than into a
ranking. **Get a real rig in, be able to see what the console is doing, measure
it, then fix what the measurement found.**

**A real rig first.** Everything downstream reads better against one. The viewer
gets a beam angle it cannot otherwise have and a plan worth drawing; the
measurement gets a rig somebody actually hung rather than a generated one; and
the 540°/270° constants task 14 complains about get real numbers. This is also
the answer to a question asked and got wrong earlier the same day: a
`default_beam_angle` on `FixtureType` does **not** free the viewer from
gdtf-import, because fixture types are built by `fixture_type_from` off a node's
port description and by the demo seed and by nothing else, and there is no
fixture type editor in the frontend, so the field would be written by nobody.

**That phase is done**, as tasks 45 and 47. A GDTF import brings the beam angle, the
travel and the geometry tree, and `stage.ts` reads the type's own range where it
has one, so the constants are the fallback rather than the answer. An MVR import
brings the rig around it: positions as transforms, trusses, layers, and meshes the
browser draws. Everything below is now measured against, or drawn from, a rig
somebody actually hung — which was the whole reason for putting this first.

**Then the console can be seen at all.** Three panels that shared one open
question — where a per-station diagnostic lives, and whether it reaches a peer.
**That question is now answered**, by task 48 and once for all three: a
diagnostic is not `ShowState`, it rides the existing `Update` broadcast on a path
of its own without going through the engine, and it reaches a peer at a *separate,
quieter threshold* that a watching console can raise as far as — and no further
than — what that peer keeps for itself. The two panels below inherit that shape
rather than re-deciding it, and the browser-reports-on-itself path the stats panel
needs already works: `log.report` is it.

**Both of those panels are now built**, as tasks 49 and 50. The System panel reads
`frame_costs` and puts the browsers beside them, and it answered the open question
the entry carried — a browser's *continuous* figures stay LOCAL to the station
serving the page, and only the exception crosses, as the `warn` line task 48's
path already carries everywhere. The wire viewer inherited both shapes without
re-deciding either, and added the one thing it had to settle for itself: a
connector describes its own traffic in *shapes*, so a new output that carries
universes gets the sheet for nothing and one that looks like nothing here adds a
component and one line in a table. **So the block task 48 opened is closed.**

**Then measure, then act on what it found** — and **both of those are now done**,
together, as task 51. Measuring first turned out to matter more than the plan
allowed for: the instrument itself was untrustworthy, two runs at 505 fixtures
disagreeing by 50%, and nothing measured with it could have been read. Fixing that
is most of why the task exists.

What it found overturned the prediction this section was ordered around. The worry
was that assembly and 59 socket writes would be the part of the frame that does not
shrink; at 5000 fixtures they are **6% of it**, and evaluating is 94%. So the
parallel-render question got its answer (rayon is the only lever) *and* its
priority (nothing is short of frame, so not yet), the viewer went imperative without
having to decide instancing at all, and the item that came out of it is one nobody
had written down: the connector draws at 29 Hz where DMX wants 40, on a frame using
a fifth of its budget.

**That last one is now task 56**, and its answer was in neither half of the frame. The
rate was held down by the station's own health report making the engine re-push the
whole rig every second — 116 ms in the output loop at 5000 fixtures, for figures that
cannot reach a lamp — and by scheduling each deadline from the moment the loop woke
rather than from the deadline it woke to, so 2.4 ms of ordinary scheduler latency
compounded into the period. 40 Hz now. Worth holding on to: **the frame cost could not
have found either**, because both live in the gaps between frames, and the Hz column
had been printing the answer since task 51 with nobody able to say what it meant.

**And universe-routing is task 57.** It went the way `OutputCoverage` already
believed — the field is a routing and the connectors obey it — and the one thing worth
carrying forward is that the entry's own reasoning about *where* to obey it was
backwards. It ruled out filtering in `render` because that would change what the
evaluation costs per output; changing what the evaluation costs per output is the whole
benefit, at 94% of a frame, and a filter at the socket makes a two-interface split cost
exactly what not splitting cost.

The viewer rewrite, the measurement and acting on what it found were built
together as task 51, and showfile-management and showfile-assets-folder together
as task 52; typed-plugin-sdk left as task 58.

**fade-curves and camera-home-presets left on 2026-09-04**, as tasks 59 and 60. The
first was never in this list at all — it was added the same day out of the user's own
question and sat under *Programming model* unplaced, which is worth noticing: it
belonged near the top, because a mechanism the console has and no show can reach is a
smaller job than anything below and a more visible one than most. The second was
first here and was what its own entry said it was, a day's work with no schema in it.
Neither answered a question that changes the order, so the rest of the list is
unmoved:

**scene-editing left on 2026-09-04**, as task 61, and it took the whole thing rather
than the picker its entry proposed as a first slice — the user's own call, and the right
one: a picker without a gizmo places a truss nobody can then move. What it changed about
the rest of this list is one entry. `mvr-xchange` said "out of scope while there is no
scene to share", and there is one now: a console can build a rig from nothing and hand
it to somebody else's software. It is unblocked, and it is where it was.

**paperwork-export left on 2026-09-04**, as task 62, and it took the first place on this
list with it. Worth carrying forward: its own entry was wrong about where it belonged,
and had been since it was written. "A read-only report is an ideal plugin, since
introspection already exposes all the data" is true of the tables and false of the
drawing — a plugin cannot measure a mesh, and a drawing is what somebody actually wanted.
The *tables* went to the station anyway, which is the entry's instinct honored properly:
what the rig weighs is now a question a plugin, the command line and curl can all ask.

**mvr-xchange left on 2026-09-05**, as task 63, and it was not on this list at all —
it sat unplaced under *Interop*, unblocked by task 61 and never moved up. Worth
noticing, because it is the second time in two days: `fade-curves` was in the same
position and for the same reason. An entry that becomes unblocked does not place
itself, and nothing here re-reads the unplaced sections when the thing they were
waiting for lands.

Two things it changed about the rest of this list. **network-interface-management is
new** and comes directly out of building it — see below; it is the first item here
that is about a gap the console has had all along rather than about something it
cannot yet do. And the entry's own description of the work was wrong in a way that
would have cost somebody a day: "mDNS discovery and a WebSocket, which this codebase
has both of" describes two mutually exclusive modes of the specification, not one
piece of work. **An entry's claim about how much is already here is worth checking
before it is used to order anything.**

**station-clock-offset left on 2026-09-05**, as task 64, and it is the *third* entry in
two days to be built from outside this list — after `fade-curves` and `mvr-xchange`, and
for the third time because nothing re-reads the unplaced sections. This one is worth
more than the pattern, though, because of what it was: not a feature the console could
not yet do but a **live correctness hole**, named in `CLAUDE.md` and in task 48's own
record, sitting under *Observability* with no number against it while eighteen items
that were all additions had one. Two consoles disagreeing about what time it is runs
every replicated fade out by their skew, silently.

**network-interface-management left on 2026-09-05**, as task 65, and it is the first
item to be built *from* this list in five — the four before it all came from outside it.
It also proves the rule directly below, which was written the same day: it went in at
number 17 as a feature, and half of what it turned out to be was a defect. Art-Net
outputs with no station named were sending from *every* console in a session, on a
protocol with no priority mechanism at all, and nothing in the list said so because
nothing had asked which station sends what. **An entry's size is not known until
somebody starts it**, and the half that mattered was not the half that was written down.

So the rule this list needs is not "re-read the unplaced sections when something is
unblocked" — that was the last lesson and it is a weaker one. It is that **a defect and
a feature do not belong in one ordering**. An item that makes the console do something
new competes on value; an item that makes it stop being wrong does not compete at all,
and putting the two in one numbered list is what let this sit unplaced. If another is
found, it goes at the top, and the reason is written here rather than argued again.

**programming-workflow left on 2026-09-09**, as task 68. It was added and built the
same day, which is a first here and worth a sentence: it went to the top because it was
the first entry about the console being *used* rather than about what it can reach —
the loop every other desk has had no whole here, a cue's contents were visible nowhere,
and there were no presets at all — and it started from decisions rather than from
questions, which is why the entry could be written in the morning and be a task by the
evening. What it found is worth carrying into the next entry that is written that way:
**two of its six packages were spent on things nobody had written down**. The
command-line plugin had not compiled since fade curves landed, and `values` is a SQL
keyword. Neither is in any list, and neither was findable before somebody started.

1. **3d-programmer-remainder** — blind, highlight, fan, and modifiers that are
   themselves dynamic. → none: the viewer landed as task 51
2. **voice-input** — speech to the command line, grammar first and NL on parse
   failure. → none
3. **nl-show-context** — what relative syntax cannot reach, and whether it is
   worth the permission it costs. → voice-input, which is what shows which
   utterances actually arrive
4. **control-transports** — MIDI and OSC as ports, in and out, with nothing
   above them decided. Was open-control-interfaces until 2026-09-02, when the
   three things people send over those ports turned out to want separate
   entries. → none
5. **dmx-input-as-layer** — incoming DMX driving the rig live, as a fifth
   `Driving` source. Everything under it is built: task 66's `inputs` rows, the
   sockets, the merge and the decoder. What is missing is the merge rule against
   the programmer and playback, which is the whole question. Was the last
   unbuilt part of timecode-workflow's neighborhood; that entry itself became
   tasks 66 and 67. → none
6. **llm-cost-overview** — token and cost accounting out of the NL plugin.
   → none
7. **openhaunt-as-plugin** — output connectors as WASM, if a connector's own
   frame rate survives the boundary. → the benchmarks from tasks 43 and 44 and
   from task 51, which measured a connector's frame at 4.77 ms for 5000 fixtures —
   the number a WASM boundary now has to be compared against, and task 56, which
   says the boundary has to survive being asked 40 times a second and not 29
8. **video-mapping-ndi** — NDI output. Scope carefully, it hides a media server.
   → openhaunt-as-plugin, as the first proof the plugin API carries heavy output
9. **plugin-language-hosts** — TS plugins, via a host plugin or as components.
   → a real TS plugin wanting to exist
10. **show-control** — MSC in and out, and MIDI and OSC as plain triggers. A
   stage manager's Go arriving at the lights, and this console sending its own
   to sound and video. → control-transports
11. **surface-layer** — a bound physical thing, which is what the transports are
   not: one event type under every surface, plus the two questions (where a
   headless surface's selection lives, where a fader's gesture begins and ends)
   that decide whether any of the three below is a week or a month.
   → control-transports for the MIDI half, nothing for the USB half
12. **midi-surfaces** — documented, and the hardware costs fifty pounds, so this
   is what proves the layer before anybody spends a weekend on USB captures.
   → surface-layer
13. **makepro-x** — MakePro X hardware. Blocked on naming what it speaks before
   it can be estimated at all. → surface-layer
14. **ma3-command-wing** — a grandMA3 command wing over USB, protocol
   undocumented and to be read off the device. → surface-layer, and
   midi-surfaces for the binding model
15. **showfile-migrations** — so a show made in the beta still opens after it.
   Added 2026-09-03, and the trigger is the beta rather than anything in the
   code: until somebody is carrying real work in a showfile, refusing one from
   another generation by name is the better trade. → the first beta
16. **plugins-that-travel** — the gaps in a mechanism that mostly exists. Added
   2026-09-03. → none, and the sharpest question in it is whether an imported
   `.pultz` should ask before running the plugins it carries
17. **parallel-render** — rayon over fixtures inside a connector's frame. Task 51
   measured evaluating at **94%** of an output frame at 5000 fixtures, which is
   the answer the question was waiting for, and `pult-render` is pure and takes
   no locks. The same measurement is why it sits here rather than at the top: the
   frame is at 19% of budget, task 56 gave it *more* headroom rather than less,
   and task 57 took the cheaper half of the same lever for the case that has one —
   an output that carries part of the rig now evaluates part of the rig. → none,
   and it should not be done until something is actually short of frame

Items 11 to 15 were added on 2026-09-02 and sit near the end rather than being
placed, because three of them are blocked on hardware being in the room and not
on anything in this repository. Any of those can move up the day the hardware is
on the desk. **show-control is the exception and the one with a case for moving
up now**: it needs a MIDI port and nothing else, and a stage manager pressing Go
is a more common way for this console to be driven than any surface in the list.

**render-modes** was added on 2026-09-04 out of the user's second look at task 53
and built the same day as task 55. What photoreal still wants — a floor lit by every
beam, bodies lit by their own beam, haze that thins with height — is listed under
`photoreal-remainder` below rather than left in the task.

**beam-overdraw** was added on 2026-09-04 out of task 53's measurement and is not
placed either: it is the answer to "why is the GPU busy" with the levers named, and
it becomes worth doing the day a rig view is short of frame on a machine somebody is
actually running a show from. Task 53 already took the free wins — sixty a second at
most, nothing drawn when nothing changed, only lit beams drawn — which is what turned
a pinned GPU into an idle one on a dark stage.

Items 16 and 17 were added on 2026-09-03 and sit near the end for a different
reason: neither is blocked on anything, and both are blocked on *time*. A
migration path is worth nothing until there is a showfile worth migrating, and
the gaps in how plugins travel are gaps rather than absences.

**parallel-render moved from the top of this list to the bottom of it on
2026-09-04**, and nothing about the item changed — what changed is that it had
been sitting at the top with its own entry saying not to do it. An item whose
trigger has not fired is not the next thing; it is the thing after the trigger
fires, and leaving it first made the list read as though the console were short
of frame. It is now beside the other two kinds of waiting: hardware on the desk,
and a beta somebody is carrying work in.

The `<T.SpotLight>` recompiling every material as a fade crossed 1% used to be
called out here as the one thing not belonging to any phase. It is gone, and not by
being fixed: task 51 removed the declarative layer that made it possible, so there is
no light count for a fade to change. The reactive-`args` geometry rebuild beside it
went the same way, which is what that entry predicted for one of them and not the
other.

### Plugins

#### openhaunt-as-plugin

Should the OpenHaunt output path, and Art-Net and sACN with it, be WASM plugins
rather than built-in connectors? The spec calls output a plugin layer already;
today `OutputPlugin` is a Rust trait inside the backend.

- Measure the 40 Hz output path through a WASM boundary before deciding. Tasks
  43 and 44 have the numbers to compare against, and they are not the numbers
  this question was first asked against: a connector's cost is now its own frame,
  2.86 ms for 2005 fixtures, not a share of a tick.
- Discovery over mDNS and the embedded MQTT broker are harder to host in a guest
  than frame emission is.
- Middle ground: keep the connectors native and expose the same registration to
  plugins, so a *new* protocol can be a plugin without moving the built-ins.

#### plugin-language-hosts

A plugin that hosts other plugins in another language, say a TypeScript host
embedding a JS runtime so plugins can be written in TS on top of it.

- Does the host API, meaning permissions, introspection and surfaces, pass
  through cleanly, or does the host become a second plugin API that drifts?
- Alternative: componentize JS directly with jco or StarlingMonkey, so a TS
  plugin is a component and no host plugin exists.
- Defer until a real TS plugin wants to exist.

### Natural language and voice

#### voice-input

Voice as an input path to the command line. The question that shapes it: an
utterance may already be valid command-line syntax, and with the NL plugin
installed it would go to the LLM anyway, costing money and latency for nothing.
Without the NL plugin it should parse directly.

- Route: try the grammar first and fall back to NL only on parse failure?
- Where speech-to-text runs, in the browser through the Web Speech API, on the
  station, or in a plugin.
- Push-to-talk against a wake word, and confirmation before destructive commands.

#### nl-show-context

"A bit darker" needs the current value and the NL plugin has none.
`plugins/natural-language-control/pult-plugin.toml` grants no data access
(`commands = false`) by design; everything goes through the command line.

Task 39 answered most of this. `at +10` and `at -10` are command-line syntax, so
"a bit darker" is an utterance the plugin can answer with no show data and no new
permission, and the one grammar and one audit trail survive. What is left is the
part relative syntax cannot reach, "make it look like the second verse", which
needs the show, and whether that is worth the safety story it costs. The
alternative is still read access with state in the prompt, which weakens the
story and grows the prompt with the rig.

#### llm-cost-overview

Token and cost accounting for the NL plugin, visible over the REST API.

- Where it is measured. The plugin sees the usage fields on each response; the
  host sees only bytes. So the plugin reports, into LOCAL state, and a
  `GET /api/...` beside `/api/config` and a panel read the same numbers.
- Per session, per show, or per station? And cost tables per provider and model
  live where, kept up to date by whom?

### Programming model

#### programming-workflow

**Built on 2026-09-09 as task 68.** The entry that was here — the decisions taken, the
six packages, the gates — is that task's record now, including the two places the entry
turned out to be wrong. It stayed unnumbered for less than a day.

#### flow-state

**Built on 2026-10-19 as task 69.** The questions that were here, and their answers,
are that task's record now.

#### effect-pool

**Built on 2026-10-21 as task 75.** The questions that were here, and their answers,
are that task's record now.

#### 3d-programmer-remainder

What is left of the spec's §Programming once the rig view (task 13), programming
in it (task 14) and effects over a selection (task 25) are done: **blind**,
**highlight** and **fan**, and modifiers that are themselves dynamic, meaning an
effect whose rate is an effect.

- Blind was built on 2026-10-29 as task 98: a flag on the show rather than a second
  buffer, so everybody is blind together or nobody is. Blind *per operator* is what is
  left, and it is a programmer buffer per operator.
- Highlight is a temporary output override for the selection, the same shape as
  home (`__home`) pointed the other way. Reuse that machinery or not?
- Fan needs an order over the selection, and `SelectionQuery` now carries one
  from task 38. Does fan reuse it, and what does fanning an unordered selection
  mean?
- A dynamic modifier is a graph rather than a value, and nothing in the schema is
  recursive yet.

### Visualization

#### rig-viewer-remainder

What task 51's viewer rewrite deliberately did not do. The beam, the haze, the strobe,
the infinite grid, the gizmo `depthTest` and the camera-transition cancel all landed;
these did not.

- **Instancing the fixture bodies.** The beams are one `InstancedMesh`; the bodies are
  individual meshes reused between frames. Task 51 measured evaluating at 94% of the
  *station's* frame and left the browser's own body-drawing cost unasked, because
  going imperative bought the option without needing to spend it. **Task 53 asked
  it**, on the 176-fixture Festival: the bodies, the trusses, the grid, the deck and
  the pool light together are under half a millisecond of GPU per frame and about a
  millisecond of CPU. Not worth instancing at this size; ask again at 5000, in a
  headed browser (see the task's traps).
- **Picking, if the bodies are instanced.** The raycast is against per-fixture objects
  today. Instanced picking means either an id buffer or a manual intersection, and it
  is the reason instancing is not free.
- **A `SpotLight` per fixture.** There is one, following the brightest, because a scene
  with thousands of real lights does not render. Whether the floor pools should instead
  be part of the beam shader is open.
- **Placement.** Moving a fixture or a truss in 3D is `scene-editing`, not this: it
  changes the show rather than the picture, so it needs gestures, snap and multi-select.

#### photoreal-remainder

What task 55's photoreal mode does not yet do, in the order it would pay:

- **A floor lit by every beam**, not by one spotlight following the brightest. Either
  a dozen real `SpotLight`s reused for the brightest dozen — never mounted or
  unmounted, task 51's rule — or a projected disc per beam drawn into the floor as a
  second additive layer, which scales the way the beams do. The second is the one
  that survives a five-thousand-fixture rig.
- **Bodies and trusses lit by the beams near them.** A head's lens already glows
  with its color; the truss above it catching light does not.
- **Haze that thins with height and with distance** from the machine. A per-show
  gradient, cheap once the density is a real quantity — which task 54 made it.
- **Exposure** as a view setting beside the work light, once there is a reason to
  look at a frame darker or brighter than ACES at one.
- Shadows are not on this list. Nothing in a rig view casts one anybody looks at.

#### beam-overdraw

What task 53's measurement found and did not fix. The beams cost about 5 ms of GPU
per frame on the Festival, and that figure is **not per pixel, per triangle or per
instruction** — rendering at 1× and 2× differs by a quarter, the haze octaves and the
cone's triangle count make no difference at all — but it scales with the number of
lit beams and halves when they are drawn single-sided and unblended. That is a
tile-based GPU serializing the blended layers stacked on one tile: the cost is the
*depth* of overlapping cones over the same pixels, and the levers are only the ones
that reduce it.

- **Frustum-cull per instance.** Every lit beam is drawn wherever the camera looks. A
  cone entirely off screen costs nothing, but one that is *behind* the camera and
  reaches past it does not, and neither does the 40 m run a shallow beam is drawn to.
- **Shorten what is drawn.** `drawnLength` runs a cone on until its whole end ring is
  under the deck, which for a beam aimed at the crowd is up to 40 m of tube covering
  the whole screen. A cap per beam angle, or a fade that ends earlier for a wide one,
  is fewer layers on every pixel.
- **Front faces only, if the back wall can be faked.** Single-sided halved the cost
  in the measurement, and the back wall of the tube is what makes the core bright.
  Whether a term in the shader can stand in for it is a picture question.
- **Not resolution, and not the noise.** Both were the obvious suspects and both were
  measured out. The `View` sheet's resolution setting is still worth having for a
  full-screen Retina display, where the tile count does finally exceed the cores.
- Measure in a *headed* browser only: a hidden tab has no frames, and headless
  Chromium's GPU is software.

### Showfiles

#### showfile-migrations

Showfiles are **not** migrated, and `SCHEMA_GENERATION` refuses one from another
generation by name rather than panicking somewhere deep in a generated
`from_columns`. That is the right trade while the console is in development and
nobody is carrying a season's work in one. It stops being the right trade the day
somebody does — so this is the entry for that day, and the trigger is the first beta.

- **What the refusal already gets right, and must keep.** Two things fail differently.
  A *shape* change inside a JSON column is invisible to the columns and silently reads
  as `None`, which only a stamp catches. A non-`Option` field added later leaves NULL
  in every existing row and panics on open, which the file says itself and which
  `a_required_column_nothing_filled_in` names. A migration path has to answer both, not
  replace the check with hope.
- **`add_missing_columns` is already half of it** — adding a field is free today. What
  it cannot do is *fill one in*, and that is precisely what a migration is: a default
  per added field, and a rewrite per changed shape.
- **The version to migrate from is already written down.** `PRAGMA user_version` is the
  stamp, so the shape is a chain of `2 → 3 → 4` steps rather than a matrix.
- **A version snapshot is a showfile too**, and there may be fifty of them in a bundle.
  Migrating on open means migrating one file; restoring an old snapshot means migrating
  another, later, on a copy that is about to become the show. Decide whether a restore
  migrates or refuses.
- **Test it against real files, not synthetic ones.** The corpus that would make this
  trustworthy is a `.pultz` per generation, checked in, opened by CI. Start collecting
  them *before* the beta rather than reconstructing them afterwards.
- What it is not: a promise that every future shape is reachable. A generation that
  cannot be migrated should still refuse by name.

#### plugins-that-travel

A show already carries its plugins — `plugin_packages` is a PERSISTED roster naming
each bundle by sha256, the bytes live in the asset store, and a station that lacks one
fetches it from a peer and verifies it (task 41). Task 52's `.pultz` export carries
`assets/`, so the bytes go with the show now as well. So the *mechanism* exists, and
what is left is the gaps in it — which is why this is an entry rather than a feature.

- **A `--plugins` directory beats the show and is not in the roster.** That is the dev
  loop working as intended, and it means a plugin somebody is developing does not
  travel with the showfile they are developing it against. Whether "install what I am
  running into this show" should be a button is the question.
- **An export does not know which assets the roster needs.** It copies the whole
  `assets/` directory, which is correct and indiscriminate; a show whose plugin was
  removed still carries its bundle. Related to whether anything ever garbage-collects
  the store, which nothing does.
- **Opening a showfile runs its plugins**, bounded by the sandbox and the manifest
  permissions and nothing else. That is already a deliberate decision, and it gets
  sharper the moment showfiles are things people email each other. Whether an imported
  `.pultz` should ask before running what it carries is the real question here.
- **Station-scoped plugin data deliberately does not travel** — it is beside
  `preferences.toml`, and credentials live there. A plugin that arrives on a new
  machine comes up unconfigured, which is right and should be *said* somewhere.
- The `api` floor already handles the version half: a bundle records what it was built
  against, and `scripts/check-api-compat.sh` proves an older one still runs.

### Interop

#### gdtf-share-panel-polish

Task 45 landed GDTF in and out, the Share behind a station credential, and a modes
table in the Fixture Types panel. What it left is the part that needs somebody to use
it against real files for a week.

- The Share's list has no manufacturer facet in the UI, only a text match across both
  names. The backend already filters by manufacturer; the panel does not offer it.
- A gobo wheel's slot names come across and its **images do not**: the archive carries
  them and nothing extracts them into the asset store, because there is nothing drawing
  a gobo yet. Task 47 built that pipeline — the asset store, `named_assets`, and a
  browser that loads what is in it — so this is now a matter of extracting the images
  on import and drawing them.
- Fine channels are folded into their coarse one by `MainAttribute`, which is right for
  every file that sets it. A file that does not is read as two parameters, one of which
  does almost nothing. Worth a heuristic on the attribute name once there is a corpus
  file that needs it.
- `ChannelFunction`'s `ModeMaster` is modeled and not acted on. A shutter's strobe rate
  is a parameter of its own here rather than a range that only exists while the shutter
  channel is in its strobe band, which is a simplification an operator will eventually
  find.

#### mvr-xchange

Built on 2026-09-05 as task 63, and kept here as a heading so a reader looking for it
lands somewhere. Its own question — whether a shared scene is a session in this
console's sense — was answered *one client per show, hosted by the leader*, and the
reasoning is in the task.

What is left of it is not a design question but an afternoon at a venue: **none of it
has been pointed at grandMA3 or Vectorworks.** The TCP half can be checked against
either in about an hour; the hosted-group half has no second implementation anywhere
and never will have until somebody points one at it.

#### octobanger-import

Built on 2026-10-28 as task 97, and kept here as a heading so a reader looking for it
lands somewhere. What is left is in the task: the app's *Document* format, which nobody
has sent, and a first run on a real prop.

#### standalone-node-show

Asked on 2026-10-29: put one flow and its timelines onto a node, so that the prop runs with
no console, the way it did on its OctoBanger. Grilled the same day. The firmware half is
OpenHaunt/node doc 16, which carries the package, the mode and the node's side of every
decision below. Verified against the code on 2026-10-29.

**What is true today.** Task 97 already turns a prop into the shape this needs: a scare
timeline (one recording row per channel, the scare's clip, an event at 0 that stops the
ambience and one at the end that plays it, an end that is the cold period), an ambient
timeline that loops, and a flow from the input's edge and a *Trigger* button to
`PlayTimeline(scare, Ignore)`. The node runs none of it. Its inputs go out on
`openhaunt/<sn>/input/<n>` and only the leader's `flows_tick` reacts. Nothing on the node
starts anything: effects, fades and looping clips carry on when the console goes, new
things don't.

**Decided:**

- **Standalone, not a fallback.** The console deploys the show and switches the node over.
  The flag survives a reboot. The console, or the node's own page, switches it back.
  Leaving stops everything and puts every output to its port default.
- **One node, alone.** A scare across several props stays the console's.
- **Authored here only.** The node's page shows status, presses the flow's buttons, and
  has one master volume that the next deploy resets.
- **A strict subset, checked before export.** Allowed: the node's own ports and speaker,
  variables, up to four timelines, and the flow kinds. Sequences and cues (`GoNext`,
  `GoToCue`, `Off`, in a flow or as a timeline event), fixtures on other nodes or DMX, and
  the speed master block the export, each named. A clip to a zone that holds this node's
  speaker exports the node's part, and lists the zone's other members without blocking. A
  zone without the node blocks.
- **A new flow kind, `Started`**: one pulse when the flow starts. On a node that is at
  boot; here, when the flow is enabled. It starts the ambience.
- **The arming delay is in the flow**: `Started` → `Delay` → set `armed`, and the edge goes
  through a `Gate` on it. The OctoBanger import turns `boot_delay_s` into that, which it
  drops today.
- **The package is a file on the node's `clips` FAT and pins its clips.** `plan()` counts a
  deployed package's clips as wanted. The node refuses to `DELETE` them.
- **It carries a hash of what it was built from.** When a deployed node is reachable, the
  Devices panel says *out of date* and offers Redeploy. Nothing is uploaded on its own.
- **Redeploying stops the show, uploads, checks, restarts.** A package that fails the check
  leaves the old one in place.

**The work, console side:**

- The check: a walk over the flow, its timelines and their events, clips and tracks,
  listing what falls outside the subset. Everything a timeline points at is typed, so this
  is a match, not a search.
- Building the package. Tracks come from the composed track (`TrackCache::compose`, so
  rows and flashes are already merged), cut to this node's fixtures, with each key
  resolved to its port through `ParameterBinding::Port` and written as change points.
  Clips come from `bounce_for`, with the zone's level and sides applied.
- `Started` in the schema, `flows.rs`, the flow editor, and the importer.
- Deploy and leave, the stale hash, the Devices panel's standalone state (read from the
  node's MQTT status), pinned clips in `plan()`.
- **One file of flow test cases** that `flows.rs` generates and both test suites run.
  The flow semantics are implemented twice, in Rust and in C, and the shared file is
  what stops them drifting apart, as `14-pixel-effects.json` does for pixel effects.

**Traps already known:**

- `plan()` deletes every stored clip nothing wants. Without the pinning above, the first
  time a deployed node is seen online again its show's sound is wiped.
- A flash erase during playback can underrun a node's audio (OpenHaunt doc 13), which is
  why a redeploy stops the show first.
- The node's clip store is about 9.8 MiB, roughly ten minutes of 32 kHz ADPCM. The
  package counts against it, and `too_big` (`infra/audio/nodes.rs`), which already says a
  clip will not fit before it is sent, is the place to say a deploy will not fit.

Rough size: a week or a week and a half here, two to three weeks in the firmware.

#### open-control-interfaces

Dissolved on 2026-09-02 into *External control* at the end of this document, and
kept here as a heading so a reader looking for it lands somewhere. It had OSC,
MIDI and control surfaces in one entry, on the assumption that they were one
piece of work. They are three: a transport, show control over it, and a bound
piece of hardware that is a different thing again. Its two questions survive, the
address-mapping one under show-control and the connector-or-plugin one under
control-transports.

### Observability

#### network-interface-management

Built on 2026-09-05 as task 65, and kept here as a heading so a reader looking for it
lands somewhere. Its own open questions were answered *six keys in `preferences.toml`
plus a per-station map on the output row*, *a name or an address, resolved at bind*, and
*refuse rather than fall back* — with one deliberate exception for listeners, since the
page is how the setting gets fixed. The reasoning is in the task.

What is left of it is not a design question: **none of it has been pointed at a machine
with two real network cards.** A loopback alias needs `sudo` and CI has one interface, so
what a venue would prove and this cannot is the ordinary case — a console on a house LAN
and a lighting network at once.

#### station-clock-offset

Built on 2026-09-05 as task 64, and kept here as a heading so a reader looking for it
lands somewhere. Its own open question — PTP against the estimator already in the
building — was answered *the estimator*, and the reason is recorded in the task rather
than in a link: `statime` ships one working platform port, kernel timestamping is
Linux-only, `clock-steering` is Unix and privileged so a console holds PTP's answer as a
software offset anyway, and an isolated show LAN has no grandmaster to sync to. Three
platform ports to arrive at the architecture the estimator starts from.

What is left of it is the thing that entry named last and got right: **if anything ever
wants sub-millisecond alignment against other departments — SMPTE, audio, video frame
alignment — that is a different question from this one**, and the survey in task 64 is
what it should start from rather than re-researching. Task 67 did not reopen it: LTC is
chased through an audio input at frame accuracy, which is a thirtieth of a second and
several orders of magnitude away from wanting PTP.

### Performance

#### parallel-render

Rayon over fixtures inside a connector's frame. Answered "no" twice before, and both
answers were against a world that no longer exists: task 29 refused it at 0.07 ms of a
35 ms tick, and there is no tick.

Task 51 is the measurement it was waiting for. Evaluating is **94% of an output frame**
at 5000 fixtures — 4.50 ms of 4.77 — and it is the only part of the frame with anything
under it, since assembly and the socket together are 6%. `pult-render` is pure, takes no
locks and touches no OS, so it is embarrassingly parallel across fixtures, and a
connector's thread is already off the engine, so this costs nothing architecturally.

**And the same measurement says not yet.** 4.77 ms is 19% of the budget. Nothing is
short of frame, and a rig that is not short of frame does not need its evaluator
parallelised — it needed whatever was holding the rate down, which task 56 found and
fixed without touching the frame at all. So the headroom is larger now, not smaller:
the same 4.5 ms frame, asked for 40 times a second instead of 29.

- Worth doing the day something is actually short of frame, and worth *not* doing
  before then.
- Evaluating came out **sublinear** in the rig between 505 and 5000 fixtures — ten
  times the rig for six and a half times the cost — so the extrapolation past 5000 is
  not the obvious one either. Measure again before assuming.

#### Partitioning computation across stations

The one part of the old multithreading item that nothing has answered.
Parallelising the render was answered with **no** (there was nothing there to
parallelise, and task 44 removed the field the other proposal wanted cheaper
writes for), but splitting the work of a show between consoles is task 10's
question and also the redundancy one. Worth asking again only when there is a
workload a single station cannot carry, and the numbers for that will be
different from any measured so far.

### Media and time

#### decoded-audio-cold-disk

Added 2026-12-24. **Task 102 was merged without having run on the Mini or the Pi**, there
being no hardware at hand, and it is to be tried on both **before the next gig**. The
question is whether the audio callback ever waits on the disk: a decoded file is mapped,
and a page that is not in memory when the mixer reaches it is a disk read on the
real-time thread. The Pi is the likelier one to fail.

- **What to do, on each:** put a file of over an hour on a timeline that station plays,
  let it decode, and *reboot the machine*, since restarting the console alone leaves the
  pages in the OS's cache. Then press Play at once, and locate far ahead several times
  while it runs. Listen for a dropout at each.
- **What to look at beside it:** the System panel should show the file under *From disk*
  and none under *In memory*, or the test measured the heap. And Play, Stop and Locate
  should answer while a second long file is still decoding, which is task 102's other half.
- **If it drops out:** `mlock` on a window round the cursor, as task 102 says.

#### dmx-input-as-layer

Incoming DMX driving the rig live — a guest console controlling part of the rig
through this one. Split out of timecode-workflow on 2026-09-07 as the thing it
deliberately did not decide.

Task 66 built everything under it: the `inputs` rows, the sockets, the merge, and a
decoder that turns a received universe into `(fixture, parameter, value)`. Task 67
finished the rest of `timecode-workflow` — the audio, the waveform, the detector and
LTC — so this is now the only part of that neighborhood left. What is missing is only
the layer itself.

- A fifth `Driving` source, evaluated at the listening station only; the data
  never crosses the link. `Patch::decode` already produces exactly the values it
  would carry, once per merged-image change.
- The merge rule against the programmer and playback is the whole question: HTP,
  LTP, per parameter, or a priority an operator sets per input row.
- And it is the one `Driving` layer that would *not* be a function of time, which
  is why it cannot simply be added to `pult-render`: a received value is state the
  listening station was told, the way `sensed_values` is, so a peer evaluating the
  same rig would need it replicated or would draw something different.

#### video-mapping-ndi

NDI output for video mapping. Almost certainly a plugin, which would be the first
real test of whether the plugin API can carry a heavy output, or else a sibling
connector.

- Frames come from where, a pixel-mapped fixture array rendered by the engine, or
  media playback? Scope this carefully. It hides a media server.

### External control

Everything that drives this console from outside a browser, and everything it
drives from outside itself. Added on 2026-09-02 out of a question about one
piece of hardware, and restructured the same day after the first draft got the
layering wrong: it filed MIDI and OSC under control surfaces, when a surface is
only one of the things people send over those ports.

Three layers, and the entries below are in that order. A **transport** is a
port: bytes and messages in and out with nothing above them decided. **Show
control** is a message meaning an act, in either direction, with no hardware
identity behind it. A **surface** is a bound physical object with state,
feedback and a learn mode, and it is the highest of the three. A MIDI controller
is a surface reached over a transport; an MSC Go from a stage manager's desk
arrives over the same transport and is not a surface at all.

#### control-transports

MIDI and OSC as ports. Nothing above them decided here on purpose.

- **A port belongs to a station, what arrives over it belongs to the show.** A
  MIDI interface is plugged into one machine, so the port list is LOCAL, in the
  shape `infra/devices/mod.rs` already uses: an actor owning a piece of LOCAL
  state and pushing it to the engine whenever it changes. What arrives is a Go,
  and a Go is SYNCED. That split is the same one a fixture connector makes, and
  it is the only part of this that is already answered.
- **Which station listens, when a session has several?** MIDI decides itself,
  since whoever has the cable has it. OSC does not: every station could bind
  8000, and then two consoles take the same Go from one packet. Worth deciding
  here rather than discovering it in a tech.
- **Outbound is half of this and the half that gets forgotten.** A transport
  that only receives makes show-control's second half impossible to write later
  without reopening this item.
- `midir` for MIDI ports, `rosc` for OSC. Neither is a large dependency.
- **Native or plugin?** Inherited from open-control-interfaces, and this is the
  cheapest place in the repository to answer it: a UDP socket and a string is
  close to free either way, so measuring a plugin on the input path here costs
  almost nothing and tells openhaunt-as-plugin something it wants to know.
- **MTC arrives here**, having been left out of task 67 deliberately: it is
  timecode over a MIDI port, and this is the entry that opens one. What it is
  *not* is a second chase — `TimelineSource` would gain an `Mtc` variant and the
  quarter-frame messages would be assembled into the same position
  `infra/audio` already writes an anchor from, at the same 20 ms threshold. The
  work is the port and the assembly, and nothing above them.

#### show-control

Triggering this console from other equipment, and triggering other equipment
from it. MSC, plus plain MIDI notes and control changes and OSC addresses used
as triggers. Both directions.

This is the item with a real theater behind it rather than a desk toy: the SM
presses Go on a prompt desk, or QLab does, and the lights take it.

**Inbound MSC is a SysEx frame this schema cannot currently express.** The frame
is `F0 7F <device id> 02 <command format> <command> <data> F7`, command format
`0x01` for lighting, and the cue argument is ASCII with `0x00` between cue
number, cue list and cue path. Check the byte-level detail against MMA RP-002
before implementing rather than against this paragraph. Two problems fall
straight out of it.

- **A cue has a number and a sequence does not.** `Cue::number` is a fractional
  f64 (`types/cue.rs:52`), which is exactly the shape MSC addresses. `Sequence`
  has `id` and `name` and nothing an SM would write down as a list number. So
  either sequences gain a number, which is a schema change with an ordering
  question behind it, or the binding table maps a string to a sequence uuid by
  hand. The second changes no data model for the sake of one protocol, and is
  the coward's answer that is probably right.
- **And `go_to_cue` takes a uuid.** Its signature is `{ cueId: string, at?:
  number }` (`types/sequence.rs:66`), so no inbound MSC GO can be spelled with
  the commands that exist today. Either a command that takes a number, or the
  lookup happens in whatever receives the message. Where that lookup lives is
  the same question as where a group name gets resolved, and should get the same
  answer.
- **GO, STOP, RESUME, TIMED_GO, ALL_OFF.** GO is `go_next` and `go_to_cue`, and
  ALL_OFF is `Sequence::off` across every sequence, which task 43 built along
  with the release fade and `Show::home_fade_ms`, so that one arrives free. STOP
  and RESUME have no equivalent and cannot get one cheaply: a fade here is a
  function of time rather than a thing being stepped, so pausing one means
  re-anchoring it, and the whole model says nothing keeps what a parameter is
  doing. That is a reason to answer "out of scope" out loud rather than leave it
  looking like an oversight.
- **An external trigger has no operator, and the oplog already has a view on
  that.** `Operation::is_undoable` requires `user_id.is_some()`
  (`events/operation.rs:196`), so an unattributed write is not undoable and not
  in the History panel, which is the same mechanism plugin stores use. A Go from
  the SM's desk probably wants to be exactly that: it happened, the log of the
  show records it, and no operator can Ctrl-Z the stage manager. Decide it
  deliberately, because minting a user for the prompt desk is also defensible
  and much harder to reverse later.
- **Outbound has nowhere in the show to hang.** Nothing says "when this cue
  goes, send this". `FollowMode` is the nearest thing and it is about this
  console's own next cue. So it is either a field on the cue, which is simple
  and puts a MIDI string in the middle of a lighting cue, or a table of rules
  keyed by event, which is one more place to look when a trigger does not fire.
  The rule table, on balance: a rig that talks to sound, video and a fog machine
  wants all of that visible together, and half of those rules will not be about
  cues at all.
- **All-call is device id `0x7F` and answering it is a choice.** A console that
  responds to every device id will take another department's Go. That is a
  station preference, not a constant.
- **What does an OSC address map onto?** Inherited from open-control-interfaces
  and still open: the path API directly (`/pult/sequences/3/go`), or the command
  line, which already has one grammar and one audit trail. It should get the
  same answer as surface-layer's question about a key press.

#### surface-layer

One event type under every control surface, and the reason the three devices
below are entries rather than one item each carrying the same questions.

**A surface is input, so `OutputPlugin` is the wrong trait.** That one is patch
to wire at a frame rate (`infra/connectors/mod.rs:97`) and has nothing a key
press fits into. Note what this layer is *not*: it sits above control-transports
and above USB, and it exists for the things a raw message does not have, which
are identity, binding, feedback and a learn mode. An MSC Go needs none of those,
which is why show-control is a separate item and not a client of this one.

- **One event type, decided before any device is decoded.** Key down and up,
  fader moved to an absolute position, encoder turned by a delta, wheel spun.
  Every decoder produces it and every binding consumes it. Skip it and the wing
  becomes a special case, and MIDI re-argues all of it afterwards.
- **Where does a key press go?** The command line is already a grammar and
  already an audit trail, and an MA-style keypad spells command-line syntax with
  its legends. Routing keys through `exec` gets one implementation and one
  history. Faders and encoders cannot go that way at a few hundred events a
  second.
- **An encoder is a `__by`, not a value.** The delta verb exists
  (`engine/mod.rs:1480`), resolves at the station above the oplog, and an
  encoder has no absolute position to send in the first place. A fader is the
  one control that genuinely wants an absolute write.
- **The hard one: a headless surface has no selection.** `selection_of(ctx)`
  (`plugins/command-line/src/lib.rs:676`) reads the selection out of the
  caller's context, and the browser fills that from a Svelte store, because a
  selection is one operator's. A wing on a desk has no store and no browser.
  Either the station starts keeping a selection per surface, which makes a
  surface a kind of operator, or a surface binds to a browser session and is
  dead without one. This decision is most of the work in the whole section, and
  every device below waits on it.
- **And no gesture boundaries.** `frontend/src/lib/stores/gesture.ts` is blunt
  about it: only the client knows where an act begins and ends, because the
  backend sees a stream of writes and no guessing at the gaps would tell a drag
  from two quick edits. A physical fader has no pointer-down to begin one. So a
  surface has to invent the boundaries from when motion stops, with a tail like
  the store's `TAIL_MS`, or every fader move costs a few hundred presses of
  Ctrl-Z to take back.
- **Learn mode splits across two lifecycles.** The binding is the show's and
  PERSISTED, so it travels in the showfile and a spare console inherits it.
  Which surface is plugged into which station is LOCAL and must not travel, or
  opening the show on a laptop claims a wing that is in another building.

#### midi-surfaces

MIDI control surfaces, on top of control-transports and surface-layer. First of
the three devices deliberately, and not because it is the most wanted: it is
documented, the hardware is cheap, and there is nothing to reverse engineer, so
it is the honest test of whether surface-layer's event type and binding model
survive contact with hardware. Finding that out on a fifty-pound controller
beats finding it out halfway through a USB capture.

- Notes and control changes map onto the event type with no decoding worth the
  name, so this entry is almost entirely surface-layer's questions with a real
  device attached.
- **A CC is 7 bits, which is 128 steps across a fader's travel.** Whether that
  is enough for an intensity fader is a question to settle with a fader in a
  hand, not by arithmetic. 14-bit CC exists in the spec and few surfaces send
  it, so assume 7 and see.
- Feedback (LED rings, motor faders) is the same problem as wing feedback and
  far cheaper to get wrong. Worth doing here first for that reason alone.
- **MTC belongs to control-transports and MSC belongs to show-control.** Neither
  is this item, and all three want to open a MIDI port, which is what
  control-transports is for.

#### makepro-x

MakePro X hardware.

**Written on 2026-09-02 from a request rather than from a device, and the first
question is unanswered: what does it speak?** USB HID, MIDI, a serial protocol,
Art-Net, or something of its own. Nothing below is worth much until the model is
named and the interface known, and this entry wants rewriting rather than
building from as it stands.

- If it turns out to be HID or MIDI, this is a mapping file over midi-surfaces
  and not an item at all, which would be the good outcome.
- If it has a protocol of its own, it is the second consumer of surface-layer
  and therefore the one that says whether the layer generalized or whether it
  was quietly shaped around whatever got decoded first.
- Feedback, as with the other two: which half is in scope.

#### ma3-command-wing

A grandMA3 command wing, over USB.

- **The protocol is not documented and MA will not publish it**, so this is read
  off the device or not at all. Reverse engineering for interoperability is on
  firm ground (EU Software Directive art. 6, DMCA 1201(f)). The complication is
  that an MA wing is also the onPC license dongle, so some of what crosses the
  bus is likely a challenge and response with nothing in it worth having, and
  that part is not something to replicate.
- **The cheap question first, and it is still unanswered: what does it enumerate
  as?** `system_profiler SPUSBDataType` with one plugged in. Checked on
  2026-09-02 with none attached, so the answer is not in this document. HID with
  a readable report descriptor is a weekend with `hidapi` and a loop watching
  which bit flips. Vendor-specific bulk or interrupt means capture instead
  (USBPcap on Windows against onPC, or `ifconfig XHC20 up` and Wireshark on
  macOS) and pressing one key a hundred times to find it in the diff. **Nobody
  should put a number on this item before that answer exists**, and the two
  answers are a week apart.
- **Keys, faders and encoders are the achievable half.** The LEDs and the
  encoder displays are output reports with their own framing, and they are a
  separate project rather than a later afternoon of the same one. Decide which
  half is in scope before starting, or the item never finishes.
- The keypad is the strongest argument in the section for routing keys through
  the command line, since the wing's key legends already are the grammar's
  words.

**Decided 2026-10-24, before building it for the Heinz Horror Garten.** The protocol
half is done (`crates/pult-wing`, `tools/wing-explorer`); this is the binding into the
console, and it answers surface-layer's questions for this device rather than in general.

- **A wing is bound to a browser.** One page claims it ("this page drives the wing"), and
  keys, encoders and faders act on *that* page's selection, command line and gestures —
  all of which already live there. With no page claiming it the wing is dark and does
  nothing — pressing a tile's target is a page's act too, so there is nobody to do it. A station-held selection is the headless answer and waits
  for a surface that needs one.
- **Whichever station it is plugged into runs it**, leader or follower. The claiming page
  may come from any station: it follows the wing over a socket of its own to the one the
  wing is on, found through that station's `stations` row, and everything the wing *does*
  still goes through the page's own station — the wing on a Pi under the desk, the screen
  on a Mac. That socket keeps no clock: the page has one estimate. MA's
  `command_wing_app.bin` is found in a local grandMA3 install and never shipped; without
  it the wing is a fault on its status row.
- **Bindings are the show's**: a PERSISTED `control_bindings` collection keyed by surface
  kind and control, so a spare and the showfile carry them. Which wing is on which station
  is LOCAL. Made with LEARN on the wing or in the Wing panel: touch a control, and its
  editor opens; *bind to what is selected* fills in a fixture parameter.
- **A fader binds to a programmer parameter or to a sequence's master.** The motor
  follows the *evaluated output* while untouched; the touch contact releases the motor and
  opens a gesture, and lifting off closes it. Motion while untouched is the motor's own and
  is never written back.
- **A key binds to** a surface tile's target (pressed exactly as a tile presses it), a
  command line, a flashed parameter (full while held), or a saved group into the page's
  selection. Unbound, the keypad types words into the page's command line and PLEASE runs
  it; CLEAR, ESC and UNDO behave as on MA (empty the line, then `clear`, then
  `clear clear`; Oops deletes a word before it is Ctrl-Z). GO is Space — Go on the cue sheet
  touched last — and GOBACK is a new `go_back`. A fader bound to a master gives its exec
  keys Go and Off for that sequence.
- **Encoders are a paged attribute bar** over the selection: five at a time, intensity
  first, UP/DOWN to page, inner knob coarse and outer ring fine (MA's own way round), a color as R, G and B.
  **Pressing one types a value**, MA's calculator: the keypad types a number into that
  encoder's card, PLEASE sets it on the selection as one gesture, ESC or a second press
  closes it. A press is never learned or bound, since what is under the knob moves with
  the selection and the page. The
  Wing panel draws the bar, since the wing has no display.
- **LEDs carry state, not decoration**: the keypad dim and bright while held, a bound key
  lit while its target is live, LEARN blinking while armed.

**Revised 2026-10-26, at the gig: the station runs the whole wing.** The first bullet
above was wrong in practice. A page busy drawing the rig lagged every key and fader
behind its main thread, and a wing whose page had closed did nothing at all. The faders,
flash keys and motors moved to the station on 10-25 (`2617f4b`). The rest followed on
10-26: keypad and command line, encoders and calculator, the dimmer wheel (MA's
`WheelMaster`, half a percent a click, which nobody has checked against a hand yet), GO,
CLEAR, OOPS, bindings, digital inputs, learning and the lights. All of it now lives in
`infra/wing_control/`, and its arithmetic is in `keys.rs` with no copy in the browser.

- **The selection is shared, not owned.** The station holds the wing's selection. The
  page that claims the wing pushes its own selection there (`wing.context`). A selection
  made on the wing (a group key, a typed `fixture 3`) is marked `from_wing` with a
  `rev`, and the claiming page takes it on as its own. A page that has not yet seen the
  wing's `rev` cannot overwrite it. With no page claiming, the wing keeps the selection
  it has.
- **GO goes on the claiming page's cue sheet touched last, or else on the sequence that
  went most recently from anywhere.** Space on the page still refuses to guess. A desk
  with no screen has to.
- **Writes are the claiming page's user's**, or the show's default operator's. A fader
  touch is one gesture, a run of encoder clicks is another (closed 400 ms after the last
  click), and Update and Store are one each. That makes OOPS on an empty line the page's
  Ctrl-Z. A flash stays unattributed: it puts back what it found, and if a press landed
  in the history, OOPS would take back the flash instead of the edit before it.
- **STORE and UPDATE are the top bar's** — the same code since task 90
  (`infra/storing.rs`), not a copy of it. UPDATE with nothing typed runs Update: each
  value goes into the cue driving it, as one gesture, and the programmer is cleared once
  every value has found its cue. Keys no cue drives go to the claiming page's Store
  dialog, already ticked. STORE followed by a master's executor key stores a new cue at
  the end of that sequence (MA's Store onto an executor), and the STORE key blinks while
  it waits. STORE followed by PLEASE opens the Store dialog. A full line like
  `store sequence 1 cue 4` is still the command line's.
- **A page is for what needs a screen.** It reads the line, the encoder bar and the
  calculator from the LOCAL `wing` row. It answers `wing_asks`: a toast, the Store
  dialog, a learned control to bind, and ESC and PLEASE while one of its dialogs is open.
  It also writes the wing's line into a command-line panel when one is open.

#### ma3-command-wing-io

The rest of the wing's rear panel. MA's `HardwareIoConnectors` row for it:
`DmxPortCount="3" DmxPortDefaultDirection="4" TimecodePortsIn="1" TimecodePortsOut="1"
DigitalIoPorts="7" MidiCount="1"`. MIDI is not wanted.

- **Digital inputs: built, 2026-10-24.** Block `0x000f`, one bit per input. A level
  rather than a press, so the station keeps the byte on the `wing` row and the page takes
  edges against it; a `Digital` control binds and learns like a key, with no LED. **Open:**
  whether a closed contact sets its bit or clears it — read as set, unconfirmed, and the
  Wing panel shows the seven live so the answer is one look.
- **DMX A–C out.** `0x000a` going to a wing has been seen, 518 bytes full and 6 partial;
  the six-byte header — which port, and what a partial frame is — has not been read. It
  would be an `OutputKind` beside Art-Net and sACN, its row naming the station the wing is
  on; nothing else in the output model changes. **Nothing is sent before a capture says
  the shape**, which is the rule that keeps the wing from being bricked.
- **DMX A–C in.** Never seen on the wire. An `inputs` row like Art-Net's, with the same
  merge, grab and record behind it.
- **LTC in and out.** Never seen; MA3 names inbound `RTC` and `DC` blocks no wing has sent
  here. In feeds the existing chase (`pult_audio::lock`) as a position rather than samples,
  if the wing decodes it itself; out is a timeline's position, if the wing encodes.
- **The question that can end the item: does the wing drive its ports for a host that
  skipped the certificate exchange?** `0x0029` is the onPC licence dongle and stays out of
  scope. If MA's own DMX only starts after it, these ports are not reachable and this
  stops there.

The capture is grandMA3 onPC on a Mac with the wing on its USB and `-DEBUGUSBDATA`
(`docs/WING-METHOD.md`, local), read through `tools/wing-probe/wingdiff.py --all`; the
steps are section W2 of `docs/gigs/hhg-to-test.md`.

#### sequence-master

Decided with the wing, 2026-10-24. **A sequence has a level, and it scales intensity
only** — the parameters in the Intensity fade group — and **only while that sequence's
fade or effect is the winning layer for the key**: the programmer, a take and home are
never dimmed by a playback fader. SYNCED on the sequence beside `active_cue_index`, so
every station and page agrees, a failover keeps it, and a show opens at full. Evaluated in
`pult-render`, so both compilations need a corpus case.
