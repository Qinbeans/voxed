/** The Rust commands, typed. Everything that changes a project happens on the other side. */

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
	type AgentChange,
	AgentChangeSchema,
	type AgentStatus,
	AgentStatusSchema,
	type Exported,
	ExportedSchema,
	type Motion,
	MotionSchema,
	type Operation,
	type Snapshot,
	SnapshotSchema,
	type Vec3,
	type Watched,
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
export const motion = async (watched: Watched): Promise<Motion> =>
	MotionSchema.parse(await invoke("motion", { watched }));
export const shapeAt = (cell: Vec3) => invoke<string | null>("shape_at", { cell });

/** The model partway through an agent's batch. Null when something newer has happened. */
export async function replayMesh(number: number, step: number): Promise<ArrayBuffer | null> {
	const bytes = await invoke<ArrayBuffer>("replay_mesh", { number, step });
	return bytes.byteLength > 0 ? bytes : null;
}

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

async function agentStatusFrom(
	command: string,
	args?: Record<string, unknown>,
): Promise<AgentStatus> {
	return AgentStatusSchema.parse(await invoke(command, args));
}

export const agentStatus = () => agentStatusFrom("agent_status");
export const switchAgents = (on: boolean) => agentStatusFrom("switch_agents", { on });
export const renewAgentToken = () => agentStatusFrom("renew_agent_token");

export function onAgentChange(tell: (change: AgentChange) => void): Promise<UnlistenFn> {
	return listen("agent-change", ({ payload }) => tell(AgentChangeSchema.parse(payload)));
}
