import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import type { Operation, Snapshot } from "$lib/core/types";
import { project } from "$lib/stores/project.svelte";
import ShapesPanel from "./ShapesPanel.svelte";

const bounds: Snapshot["shapes"][0]["bounds"] = { min: [0, 0, 0], max: [1, 1, 1] };

/** Two parts; `added` is a shape at the end of the first one. */
function snapshot(...added: string[]): Snapshot {
	const inPart = (part: string, ids: string[]) =>
		ids.map((id, position) => ({
			position,
			id,
			part,
			kind: "box" as const,
			mode: "add" as const,
			bounds,
			first: bounds,
			changed_voxels: 1,
		}));
	return {
		project: {
			name: "gun",
			file: null,
			unsaved_changes: false,
			model: { voxels: 1, bounds, size: [1, 1, 1] },
			triangles: 12,
			undo_steps: 0,
			redo_steps: 0,
			parts: [{ name: "body" }, { name: "stock", on: { part: "body", point: "back" } }],
			points: [],
			poses: {},
			clips: [],
			palette: [{ name: "wood", color: "#aa7744", voxels: 1 }],
		},
		shapes: [...inPart("body", ["frame", "rail", ...added]), ...inPart("stock", ["arm", "pad"])],
	};
}

let sent: Operation[];
beforeEach(() => {
	sent = [];
	project.selectedId = null;
	mockIPC((command, args) => {
		if (command === "model_mesh") return new ArrayBuffer(8);
		sent.push(...(args as { operations: Operation[] }).operations);
		return snapshot("box-1");
	});
	project.snapshot = snapshot();
});

it("lists shapes under their part, and orders them within it", async () => {
	render(ShapesPanel);
	const stock = within(screen.getByRole("region", { name: "stock" }));
	expect(stock.getByText("on body")).toBeTruthy();
	expect(stock.queryByText("frame")).toBeNull();
	await userEvent.click(stock.getByText("arm"));
	expect(screen.getByRole("button", { name: "Apply earlier" })).toHaveProperty("disabled", true);
	await userEvent.click(screen.getByRole("button", { name: "Apply later" }));
	expect(sent).toEqual([{ op: "reorder_shape", id: "arm", position: 1 }]);
});

it("adds to the selected shape's part, and selects the new shape there", async () => {
	project.selectedId = "rail";
	await project.add({ op: "add_shape", kind: "box" });
	expect(sent).toEqual([{ op: "add_shape", kind: "box", part: "body" }]);
	expect(project.selectedId).toBe("box-1");
});
