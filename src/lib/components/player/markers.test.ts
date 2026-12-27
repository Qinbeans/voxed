import { expect, it } from "vitest";
import { placeNames } from "./markers";

it("puts a name beside its line, and lower when the next one is close", () => {
	const markers = [
		{ x: 10, width: 60 },
		{ x: 40, width: 60 },
		{ x: 200, width: 60 },
	];
	expect(placeNames(markers, 400)).toEqual([
		{ left: 14, row: 1 },
		{ left: 44, row: 0 },
		{ left: 204, row: 0 },
	]);
});

it("goes to the left at the end, below the lines before it", () => {
	const markers = [
		{ x: 350, width: 60 },
		{ x: 395, width: 60 },
	];
	expect(placeNames(markers, 400)).toEqual([
		{ left: 286, row: 1 },
		{ left: 331, row: 2 },
	]);
});

it("leaves out names without room", () => {
	const crowded = Array.from({ length: 5 }, (_, n) => ({ x: 10 + n * 6, width: 60 }));
	expect(placeNames(crowded, 400).map((name) => name?.row ?? null)).toEqual([null, null, 2, 1, 0]);
	expect(placeNames([{ x: 10, width: 60 }], 50)).toEqual([null]);
});
