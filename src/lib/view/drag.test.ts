import { describe, expect, it } from "vitest";
import type { Shape } from "$lib/core/types";
import { type AxisPixels, alongAxis, dragOperation, inPlane } from "./drag";

/** From the front at 10 pixels to a voxel: x goes right, z goes up, y points away. */
const FRONT: AxisPixels = [
	[10, 0],
	[0, 0],
	[0, -10],
];

const bounds = { min: [0, 0, 0], max: [4, 4, 4] } as Shape["bounds"];
const box: Shape = {
	position: 0,
	id: "body",
	kind: "box",
	mode: "add",
	at: [0, 0, 0],
	size: [4, 4, 4],
	bounds,
	first: bounds,
	changed_voxels: 64,
};

describe("alongAxis", () => {
	it("counts whole voxels, to the nearest", () => {
		expect(alongAxis([24, 99], FRONT[0])).toBe(2);
		expect(alongAxis([0, -26], FRONT[2])).toBe(3);
	});

	it("does nothing along an axis that points at the viewer", () => {
		expect(alongAxis([50, 50], FRONT[1])).toBe(0);
	});
});

describe("inPlane", () => {
	it("moves in the plane that faces the viewer", () => {
		expect(inPlane([20, 30], FRONT)).toEqual([2, 0, -3]);
	});

	it("solves for axes at an angle", () => {
		const slanted: AxisPixels = [
			[8, 3],
			[1, 1],
			[-2, -9],
		];
		expect(inPlane([8 * 2 - 2 * 5, 3 * 2 - 9 * 5], slanted)).toEqual([2, 0, 5]);
	});
});

describe("dragOperation", () => {
	it("moves along one axis", () => {
		const operation = dragOperation(box, { kind: "move", axis: 2 }, [3, -20], FRONT);
		expect(operation).toEqual({ op: "edit_shape", id: "body", move_by: [0, 0, 2] });
	});

	it("grows outwards on either side", () => {
		const right = dragOperation(box, { kind: "side", side: "+x" }, [20, 0], FRONT);
		expect(right).toMatchObject({ grow: { side: "+x", by: 2 } });
		const left = dragOperation(box, { kind: "side", side: "-x" }, [-20, 0], FRONT);
		expect(left).toMatchObject({ grow: { side: "-x", by: 2 } });
	});

	it("stops shrinking at one voxel", () => {
		const operation = dragOperation(box, { kind: "side", side: "+x" }, [-500, 0], FRONT);
		expect(operation).toMatchObject({ grow: { side: "+x", by: -3 } });
	});

	it("moves one end of a line", () => {
		const line: Shape = { ...box, kind: "line", size: undefined, from: [0, 1, 0], to: [4, 1, 0] };
		const operation = dragOperation(line, { kind: "end", end: "to" }, [10, -10], FRONT);
		expect(operation).toEqual({ op: "edit_shape", id: "body", to: [5, 1, 1] });
	});
});
