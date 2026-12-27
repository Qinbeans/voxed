/** Rows of names under the time bar. */
export const ROWS = 3;
/** Free space between a line and its name, and between two names, in pixels. */
export const GAP = 4;

type Marker = { x: number; width: number };
type Name = { start: number; end: number; x: number; row: number };
export type Placed = { left: number; row: number } | null;

/**
 * Where each name goes, for markers in order from left to right: right of its line, or left of it at
 * the end of the bar. No name covers another or a line. A marker without room for its name has null.
 */
export function placeNames(markers: Marker[], width: number): Placed[] {
	const names: Name[] = [];
	const placed = markers.toReversed().map((marker): Placed => {
		const { x } = marker;
		const fits = x + GAP + marker.width <= width;
		const left = fits ? x + GAP : x - GAP - marker.width;
		if (left < 0) return null;
		const rows = [...Array(ROWS).keys()];
		// A name that goes back would be in the way of the lines before it, unless it is below them.
		for (const row of fits ? rows : rows.toReversed()) {
			const name = { start: Math.min(x, left), end: Math.max(x, left + marker.width), x, row };
			if (names.some((other) => meet(name, other))) continue;
			names.push(name);
			return { left, row };
		}
		return null;
	});
	return placed.toReversed();
}

function meet(a: Name, b: Name): boolean {
	if (a.row === b.row) return a.start < b.end + GAP && b.start < a.end + GAP;
	const [upper, lower] = a.row < b.row ? [a, b] : [b, a];
	return lower.x > upper.start - GAP && lower.x < upper.end + GAP && lower.x !== upper.x;
}
