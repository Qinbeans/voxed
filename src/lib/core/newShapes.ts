/** What the add menu and the Duplicate button ask for. */

import type { Bounds, Kind, Operation, Shape, ShapeFields } from "./types";

type AddShape = Extract<Operation, { op: "add_shape" }>;

/** Painted voxels are left out: they need cells, which only the MCP tools can paint so far. */
export const ADDABLE = ["box", "sphere", "cylinder", "cone", "wedge", "line"] as const;

/** A shape of a handy size, standing on top of the model. */
export function newShape(
	kind: Exclude<Kind, "voxels">,
	color: string,
	model: Bounds | null,
): AddShape {
	const ground = model?.max[2] ?? 0;
	const base = { op: "add_shape", kind, color } as const;
	if (kind === "line") return { ...base, from: [-4, 0, ground], to: [3, 0, ground], thickness: 2 };
	return { ...base, at: [-4, -4, ground], size: [8, 8, 8] };
}

/** The same shape again, in the same place. Null when its cells were too many to be sent here. */
export function copyOf(shape: Shape): AddShape | null {
	if (shape.cells_in_all !== undefined) return null;
	const { id, kind, cells_in_all, bounds, first, changed_voxels, ...rest } = shape;
	const fields: ShapeFields & { position?: number } = rest;
	delete fields.position;
	return { op: "add_shape", kind, ...fields };
}
