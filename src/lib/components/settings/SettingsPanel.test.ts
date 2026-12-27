import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import type { Shape, Snapshot } from "$lib/core/types";
import { project } from "$lib/stores/project.svelte";
import SettingsPanel from "./SettingsPanel.svelte";

const bounds: Shape["bounds"] = { min: [0, 0, 0], max: [4, 5, 6] };
const shown: Snapshot = {
	project: {
		name: "crate",
		file: null,
		unsaved_changes: false,
		model: { voxels: 120, bounds, size: [4, 5, 6] },
		triangles: 12,
		undo_steps: 0,
		redo_steps: 0,
		parts: [{ name: "main" }],
		points: [],
		poses: {},
		clips: [],
		palette: [{ name: "wood", color: "#aa7744", voxels: 120 }],
	},
	shapes: [
		{
			position: 0,
			id: "body",
			kind: "box",
			mode: "add",
			color: "wood",
			at: [0, 0, 0],
			size: [4, 5, 6],
			bounds,
			first: bounds,
			changed_voxels: 120,
		},
	],
};

let sent: unknown[];
beforeEach(() => {
	sent = [];
	mockIPC((command, args) => {
		if (command === "model_mesh") return new ArrayBuffer(8);
		sent.push(args);
		// Refuses everything, so the project never changes.
		throw { code: "invalid", message: "no" };
	});
	project.snapshot = shown;
	project.selectedId = "body";
});

it("sends one axis of the size with the other two, and shows the old value when refused", async () => {
	render(SettingsPanel);
	const depth = screen.getByLabelText("Size y");
	await userEvent.clear(depth);
	await userEvent.type(depth, "9");
	await userEvent.tab();
	const operation = { op: "edit_shape", id: "body", size: [4, 9, 6] };
	expect(sent).toEqual([{ operations: [operation] }]);
	await expect.poll(() => (depth as HTMLInputElement).value).toBe("5");
});

it("turns mirroring on at the origin", async () => {
	render(SettingsPanel);
	await userEvent.click(screen.getByLabelText("Mirror x"));
	expect(sent).toEqual([{ operations: [{ op: "edit_shape", id: "body", mirror: { x: 0 } }] }]);
});

it("does not wipe what is being typed when an agent changes the same shape", async () => {
	render(SettingsPanel);
	const depth = screen.getByLabelText<HTMLInputElement>("Size y");
	await userEvent.clear(depth);
	await userEvent.type(depth, "12");
	const [body] = shown.shapes;
	project.snapshot = { ...shown, shapes: [{ ...body, size: [8, 7, 6] }] };
	const width = screen.getByLabelText<HTMLInputElement>("Size x");
	await expect.poll(() => width.value).toBe("8");
	expect(depth.value).toBe("12");
	await userEvent.tab();
	// The agent's width is kept.
	const operation = { op: "edit_shape", id: "body", size: [8, 12, 6] };
	expect(sent).toEqual([{ operations: [operation] }]);
	await expect.poll(() => depth.value).toBe("7");
});
