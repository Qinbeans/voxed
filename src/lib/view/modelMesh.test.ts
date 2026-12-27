import { expect, it } from "vitest";
import { modelGeometry } from "./modelMesh";

it("reads counts, positions, colours and indices", () => {
	const bytes = new ArrayBuffer(8 + 3 * 16 + 3 * 4);
	const view = new DataView(bytes);
	view.setUint32(0, 3, true);
	view.setUint32(4, 3, true);
	for (let i = 0; i < 9; i++) view.setFloat32(8 + i * 4, i, true);
	for (let i = 0; i < 12; i++) view.setUint8(44 + i, 100 + i);
	for (let i = 0; i < 3; i++) view.setUint32(56 + i * 4, 2 - i, true);

	const geometry = modelGeometry(bytes);
	expect([...geometry.getAttribute("position").array]).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]);
	expect(geometry.getAttribute("color").array[11]).toBe(111);
	expect([...(geometry.index?.array ?? [])]).toEqual([2, 1, 0]);
});
