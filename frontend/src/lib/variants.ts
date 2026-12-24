/**
 * Picking a variant of a Rust enum by name, with the compiler checking the shape.
 *
 * serde writes `Pan` as `"Pan"` and `Gobo(1)` as `{ Gobo: 1 }`, and the station refuses
 * one written as the other. A selector only has the name, and `name as ParameterKind`
 * silences exactly the check that would have said so. A [`Builders`] table has one
 * function per variant, each returning that variant and nothing else: a wrong shape, a
 * wrong variant, or a variant added in Rust and missing here fails `npm run check`.
 */

/** The names of an enum's variants. */
export type Tag<T> = T extends string ? T : keyof T;

/** The one variant called `K`. */
export type Variant<T, K extends PropertyKey> = K extends T ? K : Extract<T, Record<K, unknown>>;

/** How each variant is made out of `C`. `Omitted` names variants nobody may pick. */
export type Builders<T, C, Omitted extends Tag<T> = never> = {
	[K in Exclude<Tag<T>, Omitted>]: (from: C) => Variant<T, K>;
};

/** The names in a table, in the order it is written. */
export function tagsOf<B extends object>(builders: B): (keyof B)[] {
	// `Object.keys` answers `string[]`; the tables are literals, so these are their keys.
	return Object.keys(builders) as (keyof B)[];
}

/** Whether a string, typically a `<select>`'s, names something in the table. */
export function isTag<B extends object>(builders: B, name: string): name is keyof B & string {
	return Object.hasOwn(builders, name);
}
