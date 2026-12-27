import { mockIPC } from "@tauri-apps/api/mocks";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Operation } from "$lib/core/types";
import { ProjectStore } from "./project.svelte";

const toast = vi.hoisted(() => ({ error: vi.fn(), success: vi.fn() }));
vi.mock("svelte-sonner", () => ({ toast }));

function snapshot(ids: string[], unsaved = false) {
	const bounds = { min: [0, 0, 0], max: [1, 1, 1] };
	const shape = { kind: "box", mode: "add", bounds, first: bounds, changed_voxels: 1 };
	return {
		project: {
			name: "crate",
			file: null,
			unsaved_changes: unsaved,
			model: { voxels: 1, bounds, size: [1, 1, 1] },
			triangles: 12,
			undo_steps: unsaved ? 1 : 0,
			redo_steps: 0,
			points: [],
			palette: [{ name: "wood", color: "#aa7744", voxels: 1 }],
		},
		shapes: ids.map((id) => ({ ...shape, id })),
	};
}

let store: ProjectStore;
beforeEach(() => {
	vi.clearAllMocks();
	store = new ProjectStore();
});

describe("ProjectStore", () => {
	it("shows what comes back, and selects a new shape", async () => {
		mockIPC((command) => (command === "model_mesh" ? new ArrayBuffer(8) : snapshot(["a", "b"])));
		await store.add({ op: "add_shape", kind: "box" });
		expect(store.selected?.id).toBe("b");
		expect(store.activeColor?.name).toBe("wood");
	});

	it("tells why something was refused, and keeps what was there", async () => {
		mockIPC((command) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			if (command === "snapshot") return snapshot(["a"]);
			throw { code: "invalid", message: "`size` is too big" };
		});
		await store.load();
		expect(await store.apply({ op: "remove_shape", id: "a" })).toBe(false);
		expect(toast.error).toHaveBeenCalledWith("`size` is too big");
		expect(store.shapes).toHaveLength(1);
	});

	it("skips drag steps that are already out of date, but never the last", async () => {
		const seen: number[] = [];
		const finished = vi.fn();
		mockIPC((command, args) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			if (command === "try_out") {
				const [first] = (args as { operations: Operation[] }).operations;
				if (first.op === "edit_shape") seen.push(first.move_by?.[0] ?? 0);
			}
			if (command === "finish_trial") finished([...seen]);
			return snapshot(["a"]);
		});
		for (let x = 1; x <= 20; x++) store.tryOut({ op: "edit_shape", id: "a", move_by: [x, 0, 0] });
		await store.finishTrial(true);
		expect(seen.at(-1)).toBe(20);
		expect(seen.length).toBeLessThan(5);
		expect(finished).toHaveBeenCalledWith(seen);
	});

	it("asks before unsaved changes go, and stays when told to", async () => {
		const asked: string[] = [];
		mockIPC((command) => {
			asked.push(command);
			return command === "model_mesh" ? new ArrayBuffer(8) : snapshot(["a"], true);
		});
		await store.load();
		const opening = store.openProject();
		expect(store.asking).toBe(true);
		store.answerUnsaved("cancel");
		await opening;
		expect(asked).not.toContain("open_project");
	});

	it("does not close when saving first was cancelled", async () => {
		mockIPC((command) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			return command === "save_project" ? null : snapshot(["a"], true);
		});
		await store.load();
		const settled = store.settleUnsaved();
		store.answerUnsaved("save");
		expect(await settled).toBe(false);
	});
});
