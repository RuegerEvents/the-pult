import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';
import type {
	DmxMode,
	ParameterKind,
	Fixture,
	FixtureAddress,
	FixtureType,
	ParameterValue
} from './generated/index.js';
import {
	addressLabel,
	channelRange,
	clashingFixtures,
	controls,
	DEFAULT_MODE,
	defaultDirectionFor,
	defaultValueFor,
	displayLabel,
	dmxAddress,
	dmxBreaks,
	droppedByMode,
	fixtureMode,
	footprint,
	formatValue,
	hasCells,
	implicitChannels,
	inCell,
	isDmx,
	kindBase,
	kindCell,
	kindFromLabel,
	kindOption,
	kindLabel,
	kindOnSlot,
	modeHas,
	modeOf,
	nextFreeAddress,
	parameterForKey,
	parameterKey,
	parameterKindLabel,
	PARAMETER_KINDS,
	splitCell
} from './patch.js';
import { aFixture, aFixtureType, aParameter } from './test-fixtures.js';

function aTestFixture(partial: Partial<Fixture> = {}): Fixture {
	return aFixture({
		id: crypto.randomUUID(),
		name: 'Spot',
		address: { Dmx: { mode: DEFAULT_MODE, breaks: [{ universe: 1, address: 1 }] } },
		...partial
	});
}

const atDmx = (universe: number, address: number, partial: Partial<Fixture> = {}) =>
	aTestFixture({
		address: { Dmx: { mode: DEFAULT_MODE, breaks: [{ universe, address }] } },
		...partial
	});

const onNode = (serial: string, universe: number | null = null) =>
	aTestFixture({ address: { OpenHaunt: { serial, universe } } });

describe('parameter keys', () => {
	it('names the plain kinds after themselves', () => {
		expect(parameterKindLabel('Intensity')).toBe('Intensity');
		expect(parameterKindLabel('ColorRgb')).toBe('ColorRgb');
	});

	it('gives each raw channel its own key', () => {
		expect(parameterKindLabel({ Raw: 5 })).toBe('Raw:5');
		expect(parameterKey({ Raw: 5 })).not.toBe(parameterKey({ Raw: 6 }));
	});

	// The backend's parameter_key writes these, so a mismatch means the patch table
	// silently shows nothing for a parameter that is in fact moving.
	it('matches the keys the backend writes', () => {
		expect(parameterKey('Intensity')).toBe('Intensity');
		expect(parameterKey({ Raw: 12 })).toBe('Raw:12');
		expect(parameterKey({ Switch: 0 })).toBe('Switch:0');
		expect(parameterKey({ Contact: 3 })).toBe('Contact:3');
		expect(parameterKey('Temperature')).toBe('Temperature');
		expect(parameterKey('Humidity')).toBe('Humidity');
		expect(parameterKey('AirQuality')).toBe('AirQuality');
		expect(parameterKey('Text')).toBe('Text');
		expect(parameterKey({ Named: 'Fog output' })).toBe('Named:Fog output');
	});

	// A node describes a port this console has no word for, and the name it gave is
	// the whole identity — in the key and on the operator's screen alike.
	it('shows a named kind under the name the device gave it', () => {
		expect(kindLabel({ Named: 'Fog output' })).toBe('Fog output');
		expect(parameterKey({ Named: 'Fog output' })).not.toBe(parameterKey({ Named: 'Tank level' }));
	});

	it('keeps every port of a numbered kind apart', () => {
		expect(parameterKey({ Contact: 0 })).not.toBe(parameterKey({ Contact: 1 }));
		expect(parameterKey({ Switch: 0 })).not.toBe(parameterKey({ Contact: 0 }));
	});
});

describe('picking a kind', () => {
	it('numbers the numbered kinds after the channel or port they are bound to', () => {
		expect(kindFromLabel('Switch', 2)).toEqual({ Switch: 2 });
		expect(kindFromLabel('Contact', 5)).toEqual({ Contact: 5 });
		expect(kindFromLabel('Raw', 7)).toEqual({ Raw: 7 });
		expect(kindFromLabel('Intensity', 5)).toBe('Intensity');
	});

	// A bare 'ColorWheel' is a kind the station refuses: the schema's carries a number.
	it('counts wheels within the type, whatever channel they are on', () => {
		for (const label of ['Gobo', 'GoboRotation', 'ColorWheel', 'Prism', 'Frost'] as const) {
			expect(kindFromLabel(label, 7)).toEqual({ [label]: 1 });
		}
		expect(kindFromLabel('ColorWheel', 7, undefined, [{ ColorWheel: 1 }, { Gobo: 2 }])).toEqual({ ColorWheel: 2 });
		expect(kindFromLabel('ColorWheel', 7, undefined, [{ ColorWheel: 2 }])).toEqual({ ColorWheel: 1 });
	});

	it('renumbers only the kinds that follow their port when one is moved', () => {
		expect(kindOnSlot({ Switch: 1 }, 4)).toEqual({ Switch: 4 });
		expect(kindOnSlot({ ColorWheel: 2 }, 4)).toEqual({ ColorWheel: 2 });
		expect(kindOnSlot({ Named: 'Fog output' }, 4)).toEqual({ Named: 'Fog output' });
		expect(kindOnSlot('Pan', 4)).toBe('Pan');
	});

	it('round-trips every kind in the picker back to the option it picks', () => {
		for (const label of PARAMETER_KINDS) {
			expect(kindOption(kindFromLabel(label, 1))).toBe(label);
		}
	});

	/**
	 * The two questions a kind gets asked, which are not the same question.
	 *
	 * `kindOption` answers "which of the fixed options is this", which is what a
	 * `<select>` needs. `kindLabel` answers "what is this called", and for a named
	 * parameter the answer is the name the device gave it — not the word "Named",
	 * which would tell an operator nothing about which port they were looking at.
	 */
	it('shows a named parameter its own name but picks the Named option', () => {
		const fog = kindFromLabel('Named', 0, 'Fog output');
		expect(fog).toEqual({ Named: 'Fog output' });
		expect(kindLabel(fog)).toBe('Fog output');
		expect(kindOption(fog)).toBe('Named');
	});

	/**
	 * A name is the whole identity of a named parameter: it is what the operator
	 * reads and what the `live_values` key is built from. An empty one would be a
	 * row with no label bound to a key of `Named:`, so it gets something visible
	 * to type over instead.
	 */
	it('never leaves a named parameter without a name', () => {
		expect(kindFromLabel('Named', 0)).toEqual({ Named: 'Unnamed' });
		expect(kindFromLabel('Named', 0, '   ')).toEqual({ Named: 'Unnamed' });
	});

	it('reads sensors and drives everything else', () => {
		expect(defaultDirectionFor({ Contact: 0 })).toBe('Input');
		expect(defaultDirectionFor('Temperature')).toBe('Input');
		expect(defaultDirectionFor({ Switch: 0 })).toBe('Output');
		expect(defaultDirectionFor('Intensity')).toBe('Output');
	});
});

describe('defaults for a kind', () => {
	it('gives color a color and intensity a number', () => {
		expect(defaultValueFor('ColorRgb')).toEqual({ type: 'Color', value: { r: 0, g: 0, b: 0, overrides: {} } });
		expect(defaultValueFor('Intensity')).toEqual({ type: 'Float', value: 0 });
		expect(defaultValueFor('GoboIndex')).toEqual({ type: 'Int', value: 0 });
	});

	it('gives a contact a boolean and a display a string', () => {
		expect(defaultValueFor({ Contact: 0 })).toEqual({ type: 'Bool', value: false });
		expect(defaultValueFor({ Switch: 1 })).toEqual({ type: 'Bool', value: false });
		expect(defaultValueFor('Text')).toEqual({ type: 'Text', value: '' });
	});
});

describe('formatting a live value', () => {
	it('shows a level as a percentage', () => {
		expect(formatValue({ type: 'Float', value: 1 })).toBe('100%');
		expect(formatValue({ type: 'Float', value: 0.5 })).toBe('50%');
		expect(formatValue({ type: 'Float', value: 0 })).toBe('0%');
	});

	it('shows a color as hex', () => {
		expect(formatValue({ type: 'Color', value: { r: 1, g: 0.5, b: 0, overrides: {} } })).toBe('#ff8000');
	});

	it('clamps a color rather than producing nonsense hex', () => {
		expect(formatValue({ type: 'Color', value: { r: 4, g: -1, b: 0, overrides: {} } })).toBe('#ff0000');
	});

	it('shows booleans and integers plainly', () => {
		expect(formatValue({ type: 'Bool', value: true })).toBe('on');
		expect(formatValue({ type: 'Int', value: 7 })).toBe('7');
	});

	it('shows text as itself, and empty text as nothing driven', () => {
		expect(formatValue({ type: 'Text', value: 'BOO' })).toBe('BOO');
		expect(formatValue({ type: 'Text', value: '' })).toBe('–');
	});

	it('shows a dash for a parameter that has never been driven', () => {
		expect(formatValue(undefined as unknown as ParameterValue)).toBe('–');
	});
});

describe('addresses', () => {
	it('tells a DMX fixture from one on a node', () => {
		expect(isDmx(atDmx(1, 1))).toBe(true);
		expect(isDmx(onNode('1a2b3c'))).toBe(false);
	});

	it('labels a DMX fixture by universe and address', () => {
		expect(addressLabel(atDmx(2, 17))).toBe('2 / 17');
	});

	it('labels a node fixture by serial, with its universe only if it gateways one', () => {
		expect(addressLabel(onNode('1a2b3c'))).toBe('1a2b3c');
		expect(addressLabel(onNode('1a2b3c', 5))).toBe('1a2b3c · universe 5');
	});
});

describe('channel ranges', () => {
	it('shows a single channel as one number', () => {
		expect(channelRange(atDmx(1, 10), 1)).toBe('10');
	});

	it('shows a multi-channel fixture as a range ending on its last channel', () => {
		expect(channelRange(atDmx(1, 10), 4)).toBe('10–13');
	});

	it('treats a zero-channel type as occupying one channel', () => {
		expect(channelRange(atDmx(1, 10), 0)).toBe('10');
	});

	it('shows nothing for a fixture that occupies no channels at all', () => {
		expect(channelRange(onNode('1a2b3c'), 4)).toBe('');
	});
});

describe('address clashes', () => {
	const span = () => 4;

	it('finds nothing wrong with fixtures that do not overlap', () => {
		expect(clashingFixtures([atDmx(1, 1), atDmx(1, 5)], span).size).toBe(0);
	});

	it('flags both fixtures when they overlap', () => {
		const a = atDmx(1, 1);
		const b = atDmx(1, 3);
		expect(clashingFixtures([a, b], span)).toEqual(new Set([a.id, b.id]));
	});

	it('flags an exact double patch', () => {
		expect(clashingFixtures([atDmx(1, 1), atDmx(1, 1)], span).size).toBe(2);
	});

	it('ignores overlaps across different universes', () => {
		expect(clashingFixtures([atDmx(1, 1), atDmx(2, 1)], span).size).toBe(0);
	});

	it('does not flag a fixture against itself', () => {
		expect(clashingFixtures([atDmx(1, 1)], span).size).toBe(0);
	});

	it('flags every fixture in a pile-up, not just the first pair', () => {
		expect(clashingFixtures([atDmx(1, 1), atDmx(1, 2), atDmx(1, 3)], span).size).toBe(3);
	});

	/// The obvious definition: every fixture against every other. Slow, and
	/// self-evidently right, which is what makes it worth comparing against.
	function clashingPairwise(fixtures: Fixture[], span: (f: Fixture) => number): Set<string> {
		const clashing = new Set<string>();
		for (const a of fixtures) {
			for (const b of fixtures) {
				const da = dmxAddress(a.address);
				const db = dmxAddress(b.address);
				if (!da || !db || a.id === b.id || da.universe !== db.universe) continue;
				const aEnd = da.address + Math.max(span(a), 1) - 1;
				const bEnd = db.address + Math.max(span(b), 1) - 1;
				if (da.address <= bEnd && db.address <= aEnd) {
					clashing.add(a.id);
					clashing.add(b.id);
				}
			}
		}
		return clashing;
	}

	it('agrees with comparing every fixture against every other one', () => {
		// The sweep is subtle — it names only the furthest-reaching overlap it has
		// seen — so it is checked against the definition on a few hundred rigs
		// rather than on the handful of cases anyone would think to write out.
		let seed = 20260826;
		const random = (n: number) => {
			seed = (seed * 1103515245 + 12345) & 0x7fffffff;
			return seed % n;
		};

		for (let round = 0; round < 300; round++) {
			const fixtures = Array.from({ length: 1 + random(12) }, () =>
				atDmx(1 + random(3), 1 + random(20))
			);
			const spans = new Map(fixtures.map((f) => [f.id, 1 + random(6)]));
			const span = (f: Fixture) => spans.get(f.id) ?? 1;

			expect(clashingFixtures(fixtures, span)).toEqual(clashingPairwise(fixtures, span));
		}
	});

	it('flags every fixture in a long chain of overlaps', () => {
		// Each overlaps only its neighbors, so nothing is caught by a single
		// far-reaching fixture — the sweep has to carry the right one forward.
		const fixtures = Array.from({ length: 20 }, (_, i) => atDmx(1, 1 + i * 2));
		expect(clashingFixtures(fixtures, () => 3).size).toBe(20);
	});

	it('flags nothing in a rig that is packed but not overlapping', () => {
		const fixtures = Array.from({ length: 50 }, (_, i) => atDmx(1, 1 + i * 4));
		expect(clashingFixtures(fixtures, () => 4).size).toBe(0);
	});

	it('never flags a fixture that has no channels to clash over', () => {
		const node = onNode('1a2b3c', 1);
		const light = atDmx(1, 1);
		expect(clashingFixtures([node, light, onNode('1a2b3c', 1)], span).size).toBe(0);
	});
});

describe('the next free address', () => {
	const span = () => 4;

	it('starts at one in an empty universe', () => {
		expect(nextFreeAddress([], 1, span)).toBe(1);
		expect(nextFreeAddress([atDmx(2, 1)], 1, span)).toBe(1);
	});

	it('lands after the last fixture in the universe', () => {
		expect(nextFreeAddress([atDmx(1, 1), atDmx(1, 5)], 1, span)).toBe(9);
	});

	it('is not moved by fixtures that are not on DMX at all', () => {
		expect(nextFreeAddress([onNode('1a2b3c', 1), atDmx(1, 1)], 1, span)).toBe(5);
	});
});

describe('the mode a fixture is patched in', () => {
	const aMode = (name: string, breaks: number[], keys: string[]): DmxMode => ({
		name,
		breaks,
		channels: keys.map((parameter_key, at) => ({
			parameter_key,
			break_index: 0,
			offsets: [at + 1],
			default: 0,
			functions: [],
			emitter: null
		}))
	});

	const aType = (modes: DmxMode[], channelCount = 0): FixtureType => ({
		id: 'a-type',
		name: 'Head',
		manufacturer: 'Nobody',
		short_name: '',
		long_name: '',
		description: '',
		channel_count: channelCount,
		parameters: [],
		dmx_modes: modes,
		physical: {
			weight_kg: null,
			power_w: null,
			dimensions_m: null,
			connectors: [],
			leg_height_m: null,
			operating_temperature: null,
			beam_angle_deg: null
		},
		geometry: [],
		source: 'Manual',
		plan_symbol: 'Auto',
		thumbnail: null,
		cells: 0
	});

	const inMode = (name: string): FixtureAddress => ({
		Dmx: { mode: name, breaks: [{ universe: 1, address: 1 }] }
	});

	it('is the one it names', () => {
		const type = aType([aMode('Standard', [10], ['Pan']), aMode('Basic', [4], ['Intensity'])]);
		expect(modeOf(type, inMode('Basic'))?.name).toBe('Basic');
	});

	it('falls back to the first when the file has been revised out from under it', () => {
		const type = aType([aMode('Standard', [10], ['Pan'])]);
		expect(
			modeOf(type, inMode('Extended'))?.name,
			'going to the wrong mode beats going dark',
		).toBe('Standard');
	});

	it('is nothing at all for a type that names none, which still has one', () => {
		const type = aType([], 4);
		expect(modeOf(type, inMode(DEFAULT_MODE))).toBeNull();
		expect(
			footprint(type, inMode(DEFAULT_MODE)),
			'and its footprint is what the patch panel always showed',
		).toEqual([4]);
	});

	it('reports a footprint per break', () => {
		const type = aType([aMode('Split', [10, 2], ['Pan'])]);
		expect(footprint(type, inMode('Split'))).toEqual([10, 2]);
	});

	it('says which parameters it carries, and a type with no modes carries everything', () => {
		const mode = aMode('Basic', [2], ['Intensity', 'ColorRgb']);
		expect(modeHas(mode, 'Intensity')).toBe(true);
		expect(modeHas(mode, 'Zoom')).toBe(false);
		expect(modeHas(null, 'Zoom'), 'a type with no modes places everything').toBe(true);
	});

	it('names what a change would stop sending, before it is made', () => {
		const basic = aMode('Basic', [2], ['Intensity', 'ColorRgb']);
		expect(droppedByMode(basic, ['Intensity', 'Zoom', 'Gobo:1'])).toEqual(['Zoom', 'Gobo:1']);
		expect(droppedByMode(basic, ['Intensity'])).toEqual([]);
	});
});

describe('an address with more than one break', () => {
	const twoBreaks: FixtureAddress = {
		Dmx: {
			mode: 'Split',
			breaks: [
				{ universe: 1, address: 5 },
				{ universe: 7, address: 100 }
			]
		}
	};

	it('answers the first for anything that means "where is it patched"', () => {
		expect(dmxAddress(twoBreaks)).toEqual({ universe: 1, address: 5 });
	});

	it('hands back every one to anything that has to see them all', () => {
		expect(dmxBreaks(twoBreaks)).toHaveLength(2);
		expect(dmxBreaks(twoBreaks)[1]).toEqual({ universe: 7, address: 100 });
	});

	it('reads as being in two places, because it is', () => {
		expect(addressLabel(aTestFixture({ address: twoBreaks }))).toBe('1 / 5 + 7 / 100');
	});

	it('is empty for a fixture on a node', () => {
		expect(dmxBreaks(onNode('1a2b3c').address)).toEqual([]);
		expect(fixtureMode(onNode('1a2b3c').address)).toBeNull();
	});
});

describe('what an operator calls a parameter', () => {
	/**
	 * The third label, and the reason there are three: `kindLabel` round-trips through
	 * the type editor's selector and `parameterKindLabel` is the `live_fades` key.
	 * Neither is a name to put in front of somebody.
	 */
	it('says color rather than the map key', () => {
		expect(displayLabel('ColorRgb')).toBe('Color');
		expect(displayLabel('ColorTemperature')).toBe('Color temp.');
		expect(displayLabel({ ColorWheel: 1 })).toBe('Color wheel 1');
	});

	/** A number an operator counts from, not a tagged variant. */
	it('numbers an indexed kind the way a person reads it', () => {
		expect(displayLabel({ Gobo: 2 })).toBe('Gobo 2');
		expect(displayLabel({ GoboRotation: 1 })).toBe('Gobo rotation 1');
		expect(displayLabel({ Contact: 3 })).toBe('Contact 3');
	});

	it('leaves a plain kind alone and gives a named one its own name', () => {
		expect(displayLabel('Intensity')).toBe('Intensity');
		expect(displayLabel({ Named: 'Fog output' })).toBe('Fog output');
	});

	/**
	 * And it is not the key: the two must not be confused, because one opens a map
	 * and the other is read by a person.
	 */
	it('is not the map key', () => {
		expect(parameterKey({ Gobo: 2 })).toBe('Gobo:2');
		expect(displayLabel({ Gobo: 2 })).not.toBe(parameterKey({ Gobo: 2 }));
	});
});

/**
 * How a cell is spelled as a key: `testdata/cell-keys.json`, read here and by
 * `crates/pult-schema/tests/cell_keys.rs`. Every map in the console is keyed by that
 * string, so a pixel spelled one way here and another on the station is lost.
 */
describe('the cell keys the station agrees with', () => {
	type Corpus = {
		kinds: { name: string; kind: ParameterKind; key: string }[];
		keys: { name: string; key: string; base: string; cell: number | null }[];
	};
	const corpus: Corpus = JSON.parse(
		readFileSync(new URL('../../../testdata/cell-keys.json', import.meta.url), 'utf8')
	);
	for (const c of corpus.kinds) {
		it(`spells ${c.name}`, () => expect(parameterKey(c.kind)).toBe(c.key));
	}
	for (const c of corpus.keys) {
		it(`reads ${c.name}`, () => expect(splitCell(c.key)).toEqual([c.base, c.cell]));
	}
});

describe('a type with cells', () => {
	const bar = aFixtureType({
		cells: 3,
		parameters: [
			aParameter({ kind: 'Intensity', default_value: { type: 'Float', value: 0 } }),
			aParameter({
				kind: 'ColorRgb',
				default_value: { type: 'Color', value: { r: 0, g: 0, b: 0, overrides: {} } },
				per_cell: true
			})
		]
	});
	it('lists its master and then each cell', () => {
		expect(controls(bar).map((c) => parameterKey(c.kind))).toEqual([
			'Intensity',
			'ColorRgb@1',
			'ColorRgb@2',
			'ColorRgb@3'
		]);
	});
	it('reads a cell key back to its parameter and no further', () => {
		expect(parameterForKey(bar, 'ColorRgb@2')?.kind).toBe('ColorRgb');
		expect(parameterForKey(bar, 'ColorRgb@4')).toBeNull();
		expect(parameterForKey(bar, 'ColorRgb')).toBeNull();
		expect(parameterForKey(bar, 'Intensity')?.kind).toBe('Intensity');
		expect(hasCells(bar)).toBe(true);
	});
	it('labels a cell the way an operator counts', () => {
		expect(displayLabel(inCell('ColorRgb', 7))).toBe('Color 7');
		expect(kindBase(inCell({ Gobo: 2 }, 3))).toEqual({ Gobo: 2 });
		expect(kindCell(inCell('Pan', 3))).toBe(3);
	});
});

describe('the implicit layout', () => {
	const rgb = (emitters: string[]) =>
		aParameter({
			kind: 'ColorRgb',
			default_value: { type: 'Color', value: { r: 1, g: 1, b: 1, overrides: {} } } as never,
			emitters: emitters.map((name) => ({ name, rgb: null, subtractive: false }))
		});
	const dimmer = aParameter({ kind: 'Intensity', default_value: { type: 'Float', value: 0 } as never });

	// The schema's `implicit_width` is the authority; this is the editor's copy of it.
	it('gives a color a byte per emitter, and three where it names none', () => {
		expect(implicitChannels([dimmer, rgb(['Red', 'Green', 'Blue', 'White']), dimmer])).toEqual([1, 2, 6]);
		expect(implicitChannels([rgb([]), dimmer])).toEqual([1, 4]);
	});
});
