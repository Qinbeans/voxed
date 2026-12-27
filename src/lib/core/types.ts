/** What the Rust side sends and takes. The shapes of the JSON are those of the MCP tools. */

import { z } from "./zod";

const Vec3Schema = z.tuple([z.number(), z.number(), z.number()]);
const BoundsSchema = z.object({ min: Vec3Schema, max: Vec3Schema });
const DirectionSchema = z.enum(["+x", "-x", "+y", "-y", "+z", "-z"]);
const AxisSchema = z.enum(["x", "y", "z"]);
const KindSchema = z.enum(["box", "sphere", "cylinder", "cone", "wedge", "line", "voxels"]);
const ModeSchema = z.enum(["add", "cut", "recolor"]);
const SectionSchema = z.enum(["round", "box"]);
const MirrorSchema = z.object({
	x: z.number().optional(),
	y: z.number().optional(),
	z: z.number().optional(),
});
const RepeatSchema = z.object({ count: z.number(), step: Vec3Schema });

const ShapeSchema = z.object({
	/** Place in its part's list. */
	position: z.number(),
	id: z.string(),
	/** Left out when the project has only one. */
	part: z.string().optional(),
	kind: KindSchema,
	mode: ModeSchema,
	color: z.string().optional(),
	at: Vec3Schema.optional(),
	size: Vec3Schema.optional(),
	axis: AxisSchema.optional(),
	direction: DirectionSchema.optional(),
	flat: DirectionSchema.optional(),
	from: Vec3Schema.optional(),
	to: Vec3Schema.optional(),
	section: SectionSchema.optional(),
	thickness: z.union([z.number(), z.tuple([z.number(), z.number()])]).optional(),
	mirror: MirrorSchema.optional(),
	repeat: RepeatSchema.optional(),
	cells: z.array(Vec3Schema).optional(),
	cells_in_all: z.number().optional(),
	/** Repeats and mirrored copies included. */
	bounds: BoundsSchema,
	/** The shape alone. */
	first: BoundsSchema,
	changed_voxels: z.number(),
});

const PaletteColorSchema = z.object({ name: z.string(), color: z.string(), voxels: z.number() });
const PointSchema = z.object({ name: z.string(), position: Vec3Schema, part: z.string() });
const MarkerSchema = z.object({ name: z.string(), at: z.number() });
const ClipSchema = z.object({
	name: z.string(),
	/** In seconds, like all times. */
	duration: z.number(),
	loop: z.boolean(),
	markers: z.array(MarkerSchema),
});
const PartSchema = z.object({
	name: z.string(),
	/** Left out for the one that carries the others. */
	on: z.object({ part: z.string(), point: z.string() }).optional(),
});

export const SnapshotSchema = z.object({
	project: z.object({
		name: z.string(),
		file: z.string().nullable(),
		unsaved_changes: z.boolean(),
		model: z.object({
			voxels: z.number(),
			bounds: BoundsSchema.nullable(),
			size: Vec3Schema.nullable(),
		}),
		triangles: z.number().nullable(),
		undo_steps: z.number(),
		redo_steps: z.number(),
		parts: z.array(PartSchema),
		points: z.array(PointSchema),
		/** By name. What is in them is only for the Rust side. */
		poses: z.record(z.string(), z.unknown()),
		clips: z.array(ClipSchema),
		palette: z.array(PaletteColorSchema),
	}),
	shapes: z.array(ShapeSchema),
});

const ShapeIdsSchema = z.array(z.string());

/** Three rows of four: a turn, and a move in the last column. */
const row = [z.number(), z.number(), z.number(), z.number()] as const;
const PlaceSchema = z.tuple([...row, ...row, ...row]);

/** A pose or clip, worked out for each step it is shown in. */
export const MotionSchema = z.object({
	/** One for a pose; for a clip as many a second as in the game. `parts` in their order. */
	frames: z.array(z.object({ at: z.number(), parts: z.array(PlaceSchema) })),
	/** Around everything it reaches. */
	bounds: BoundsSchema.nullable(),
});

/** What an agent did to the project, sent when it happens. */
export const AgentChangeSchema = z.object({
	number: z.number(),
	tool: z.string(),
	difference: z.object({
		added: ShapeIdsSchema,
		changed: ShapeIdsSchema,
		removed: ShapeIdsSchema,
		/** Old name and new name. */
		renamed: z.array(z.tuple([z.string(), z.string()])),
		reordered: z.boolean(),
		palette: z.boolean(),
		points: z.boolean(),
		parts: z.boolean(),
		/** Clips that are new, changed or gone. */
		clips: z.array(z.string()),
	}),
	/** Another project is open now. */
	opened: z.boolean(),
	/** For a batch: the shapes each step of its replay is about. */
	steps: z.array(ShapeIdsSchema),
});

/** Whether agents can connect, and how. */
export const AgentStatusSchema = z.object({
	/** Null while they cannot. */
	url: z.string().nullable(),
	token: z.string(),
	/** Whether the address is the same each time. */
	usual: z.boolean(),
});

export const ExportedSchema = z.object({ file: z.string() });

export type Vec3 = z.infer<typeof Vec3Schema>;
export type Bounds = z.infer<typeof BoundsSchema>;
export type Direction = z.infer<typeof DirectionSchema>;
export type Axis = z.infer<typeof AxisSchema>;
export type Kind = z.infer<typeof KindSchema>;
export type Mode = z.infer<typeof ModeSchema>;
export type Section = z.infer<typeof SectionSchema>;
export type Mirror = z.infer<typeof MirrorSchema>;
export type Repeat = z.infer<typeof RepeatSchema>;
export type Shape = z.infer<typeof ShapeSchema>;
export type PaletteColor = z.infer<typeof PaletteColorSchema>;
export type Part = z.infer<typeof PartSchema>;
export type Point = z.infer<typeof PointSchema>;
export type Clip = z.infer<typeof ClipSchema>;
export type Motion = z.infer<typeof MotionSchema>;
export type PartPlaces = Motion["frames"][0]["parts"];
/** A pose or clip to look at. */
export type Watched = { kind: "pose" | "clip"; name: string };
export type Snapshot = z.infer<typeof SnapshotSchema>;
export type AgentChange = z.infer<typeof AgentChangeSchema>;
export type AgentStatus = z.infer<typeof AgentStatusSchema>;
export type Exported = z.infer<typeof ExportedSchema>;

export const AXES = AxisSchema.options;
export const DIRECTIONS = DirectionSchema.options;

/** The settings of a shape that a request may carry; which of them apply depends on `kind`. */
export type ShapeFields = Partial<
	Omit<Shape, "position" | "id" | "kind" | "cells_in_all" | "bounds" | "first" | "changed_voxels">
>;

export interface ShapeChanges extends ShapeFields {
	new_id?: string;
	kind?: Kind;
	move_by?: Vec3;
	grow?: { side: Direction; by: number };
}

/** One change, exactly as in the MCP server's `batch`. */
export type Operation =
	| ({ op: "add_shape"; id?: string; kind: Kind } & ShapeFields)
	| ({ op: "edit_shape"; id: string } & ShapeChanges)
	| { op: "remove_shape"; id: string }
	| { op: "reorder_shape"; id: string; position: number }
	| { op: "set_palette"; colors: { name: string; color: string }[]; replace?: boolean }
	| { op: "edit_color"; name: string; color?: string; new_name?: string }
	| { op: "set_point"; name: string; position: Vec3; part?: string }
	| { op: "remove_point"; name: string; part?: string };
