/**
 * From mouse movement to whole voxels. The view has no perspective, so a voxel along an axis is
 * the same number of pixels everywhere.
 */

import type { Direction, Operation, Shape, Vec3 } from "$lib/core/types";

/** Pixels right and down. */
export type Pixels = [number, number];
/** For x, y and z: what one voxel that way looks like on screen. */
export type AxisPixels = [Pixels, Pixels, Pixels];

/** Something to drag on the selected shape. */
export type Handle =
	| { kind: "move"; axis: number }
	| { kind: "side"; side: Direction }
	| { kind: "end"; end: "from" | "to" };

const dot = (a: Pixels, b: Pixels) => a[0] * b[0] + a[1] * b[1];

export const axisOf = (side: Direction): number => "xyz".indexOf(side[1]);

/** Whole voxels along one axis; 0 when the axis points at the viewer. */
export function alongAxis(moved: Pixels, voxel: Pixels): number {
	const length = dot(voxel, voxel);
	return length < 1e-6 ? 0 : Math.round(dot(moved, voxel) / length) + 0;
}

/** Whole voxels in the plane that faces the viewer the most, so the two axes seen best. */
export function inPlane(moved: Pixels, axes: AxisPixels): Vec3 {
	// Of the three pairs, the one whose voxel face covers the most pixels.
	const pairs = [
		[0, 1],
		[0, 2],
		[1, 2],
	] as const;
	const area = ([a, b]: readonly [number, number]) =>
		axes[a][0] * axes[b][1] - axes[a][1] * axes[b][0];
	const [a, b] = [...pairs].sort((one, other) => Math.abs(area(other)) - Math.abs(area(one)))[0];
	const covered = area([a, b]);
	const result: Vec3 = [0, 0, 0];
	if (Math.abs(covered) < 1e-6) return result;
	result[a] = Math.round((moved[0] * axes[b][1] - moved[1] * axes[b][0]) / covered) + 0;
	result[b] = Math.round((axes[a][0] * moved[1] - axes[a][1] * moved[0]) / covered) + 0;
	return result;
}

/** What to ask for when a handle has been dragged this far from where the drag began. */
export function dragOperation(
	shape: Shape,
	handle: Handle,
	moved: Pixels,
	axes: AxisPixels,
): Operation {
	const edit = { op: "edit_shape", id: shape.id } as const;
	if (handle.kind === "move") {
		const by: Vec3 = [0, 0, 0];
		by[handle.axis] = alongAxis(moved, axes[handle.axis]);
		return { ...edit, move_by: by };
	}
	if (handle.kind === "side") {
		const axis = axisOf(handle.side);
		const outwards = handle.side[0] === "+" ? 1 : -1;
		const by = alongAxis(moved, axes[axis]) * outwards;
		// Past the other side there is nothing left; stop at one voxel.
		const size = shape.size?.[axis] ?? 1;
		return { ...edit, grow: { side: handle.side, by: Math.max(by, 1 - size) } };
	}
	const start = shape[handle.end] ?? [0, 0, 0];
	const by = inPlane(moved, axes);
	const end: Vec3 = [start[0] + by[0], start[1] + by[1], start[2] + by[2]];
	return { ...edit, [handle.end]: end };
}
