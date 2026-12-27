import { expect, it } from "vitest";
import { partGeometries } from "./modelMesh";

it("reads counts, positions, colours and indices, and shares them out by part", () => {
	// Six vertices, and a triangle for each of two parts with an empty one between them.
	const bytes = new ArrayBuffer(12 + 6 * 16 + 6 * 4 + 3 * 4);
	const view = new DataView(bytes);
	for (const [place, count] of [6, 6, 3].entries()) view.setUint32(place * 4, count, true);
	for (let i = 0; i < 18; i++) view.setFloat32(12 + i * 4, i, true);
	for (let i = 0; i < 24; i++) view.setUint8(84 + i, 100 + i);
	for (let i = 0; i < 6; i++) view.setUint32(108 + i * 4, 5 - i, true);
	for (const [part, count] of [3, 0, 3].entries()) view.setUint32(132 + part * 4, count, true);

	const parts = partGeometries(bytes);
	expect(parts.map(({ drawRange }) => drawRange)).toEqual([
		{ start: 0, count: 3 },
		{ start: 3, count: 0 },
		{ start: 3, count: 3 },
	]);
	const [first] = parts;
	expect(first.getAttribute("position").array[17]).toBe(17);
	expect(first.getAttribute("color").array[23]).toBe(123);
	expect([...(first.index?.array ?? [])]).toEqual([5, 4, 3, 2, 1, 0]);
	expect(parts[2].boundingSphere?.radius).toBeGreaterThan(0);
	expect(partGeometries(new ArrayBuffer(8))).toEqual([]);
});
