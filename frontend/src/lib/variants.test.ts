import { describe, expect, it } from 'vitest';
import { isTag, tagsOf, type Builders } from './variants.js';

/** Shaped the way ts-rs writes a Rust enum: two bare variants and two that carry something. */
type Kind = 'Pan' | 'Tilt' | { Gobo: number } | { Cell: { cell: number; of: Kind } };

const KINDS: Builders<Kind, number, 'Cell'> = {
	Tilt: () => 'Tilt',
	Pan: () => 'Pan',
	Gobo: (n) => ({ Gobo: n })
};

describe('a table of variants', () => {
	it('lists its names in the order written and knows them', () => {
		expect(tagsOf(KINDS)).toEqual(['Tilt', 'Pan', 'Gobo']);
		expect(isTag(KINDS, 'Gobo')).toBe(true);
		expect(isTag(KINDS, 'Cell')).toBe(false);
		expect(isTag(KINDS, 'toString')).toBe(false);
	});

	// Checked by `npm run check`, not by running: each `@ts-expect-error` is itself an
	// error the day the line under it starts to compile.
	it('refuses, at compile time, what the station would refuse', () => {
		const tables: Builders<Kind, number, 'Cell'>[] = [
			// @ts-expect-error a variant that carries a number, written bare
			{ Pan: () => 'Pan', Tilt: () => 'Tilt', Gobo: () => 'Gobo' },
			// @ts-expect-error another variant than the one named
			{ Pan: () => 'Tilt', Tilt: () => 'Tilt', Gobo: (n) => ({ Gobo: n }) },
			// @ts-expect-error a variant the schema has and the table does not
			{ Pan: () => 'Pan', Tilt: () => 'Tilt' }
		];
		expect(tables).toHaveLength(3);
	});
});
