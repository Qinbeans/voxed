/** The Rust commands, typed. Everything that changes a project happens on the other side. */

import { invoke } from "@tauri-apps/api/core";
import {
	type Exported,
	ExportedSchema,
	type Operation,
	type Snapshot,
	SnapshotSchema,
	type Vec3,
} from "./types";

async function snapshotFrom(command: string, args?: Record<string, unknown>): Promise<Snapshot> {
	return SnapshotSchema.parse(await invoke(command, args));
}

async function maybeSnapshotFrom(
	command: string,
	args: Record<string, unknown>,
): Promise<Snapshot | null> {
	return SnapshotSchema.nullable().parse(await invoke(command, args));
}

export const snapshot = () => snapshotFrom("snapshot");
export const modelMesh = () => invoke<ArrayBuffer>("model_mesh");
export const shapeAt = (cell: Vec3) => invoke<string | null>("shape_at", { cell });

export const apply = (operations: Operation[]) => snapshotFrom("apply", { operations });
export const tryOut = (operations: Operation[]) => snapshotFrom("try_out", { operations });
export const finishTrial = (keep: boolean) => snapshotFrom("finish_trial", { keep });
export const undo = () => snapshotFrom("undo");
export const redo = () => snapshotFrom("redo");

export const newProject = (discard: boolean) => snapshotFrom("new_project", { discard });

/** These three open a dialog, and answer null when it is cancelled. */
export const openProject = (discard: boolean) => maybeSnapshotFrom("open_project", { discard });
export const saveProject = (choose: boolean) => maybeSnapshotFrom("save_project", { choose });
export async function exportModel(): Promise<Exported | null> {
	return ExportedSchema.nullable().parse(await invoke("export_model"));
}
