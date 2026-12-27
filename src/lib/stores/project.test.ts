import { mockIPC } from "@tauri-apps/api/mocks";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentChange, Operation } from "$lib/core/types";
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
			parts: [{ name: "main" }],
			points: [],
			poses: {},
			clips: [],
			palette: [{ name: "wood", color: "#aa7744", voxels: 1 }],
		},
		shapes: ids.map((id, position) => ({ ...shape, id, position })),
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

function change(number: number, more: Partial<AgentChange> = {}): AgentChange {
	const none = { added: [], changed: [], removed: [], renamed: [], reordered: false };
	const difference = {
		...none,
		palette: false,
		points: false,
		parts: false,
		clips: [],
		...more.difference,
	};
	return { number, tool: "batch", opened: false, steps: [], ...more, difference };
}

function difference(some: Partial<AgentChange["difference"]>): AgentChange["difference"] {
	return some as AgentChange["difference"];
}

describe("ProjectStore, while an agent works", () => {
	it("keeps the selection, also when the shape gets another name", async () => {
		let ids = ["a", "b"];
		mockIPC((command) => (command === "model_mesh" ? new ArrayBuffer(8) : snapshot(ids)));
		await store.load();
		store.selectedId = "a";
		ids = ["b", "c", "z"];
		store.agentChanged(
			change(1, { difference: difference({ renamed: [["a", "z"]], added: ["c"] }) }),
		);
		await expect.poll(() => store.selected?.id).toBe("z");
		expect(store.opened).toBe(1);
		expect(store.activity?.text).toBe("Agent added c, renamed a to z");
		expect(store.activity?.places).toHaveLength(2);
	});

	it("shows a burst in few steps, and the last state", async () => {
		let asked = 0;
		mockIPC((command) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			asked++;
			return snapshot(["a"]);
		});
		for (let number = 1; number <= 50; number++)
			store.agentChanged(change(number, { difference: difference({ changed: ["a"] }) }));
		await expect.poll(() => store.activity).not.toBeNull();
		expect(asked).toBeLessThan(4);
	});

	it("never leaves out a change that came while it was asking", async () => {
		let ids = ["a"];
		mockIPC((command) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			const answer = snapshot(ids);
			if (ids.length === 1) {
				// Too late for this answer.
				ids = ["a", "b"];
				store.agentChanged(change(2, { difference: difference({ added: ["b"] }) }));
			}
			return answer;
		});
		store.agentChanged(change(1, { difference: difference({ added: ["a"] }) }));
		await expect.poll(() => store.shapes.length).toBe(2);
		expect(store.activity?.text).toBe("Agent added b");
	});

	it("looks afresh at a project an agent opened", async () => {
		mockIPC((command) => (command === "model_mesh" ? new ArrayBuffer(8) : snapshot(["a"])));
		await store.load();
		store.selectedId = "a";
		store.agentChanged(change(1, { opened: true }));
		await expect.poll(() => store.opened).toBe(2);
		expect(store.selectedId).toBeNull();
	});

	it("replays a batch, until a person does something", async () => {
		const seen: number[] = [];
		mockIPC((command, args) => {
			if (command === "model_mesh") return new ArrayBuffer(100);
			if (command !== "replay_mesh") return snapshot(["a", "b", "c"]);
			const { step } = args as { step: number };
			seen.push(step);
			return new ArrayBuffer(10 + step);
		});
		await store.load();
		const batch = change(1, { steps: [["a"], ["b"], ["c"]] });
		store.agentChanged(batch);
		await expect.poll(() => store.mesh?.byteLength).toBe(10);
		// The panels are not kept waiting.
		expect(store.shapes).toHaveLength(3);
		await expect.poll(() => store.mesh?.byteLength).toBe(100);
		expect(seen).toEqual([0, 1, 2]);

		store.agentChanged(batch);
		await expect.poll(() => store.mesh?.byteLength).toBe(10);
		await store.undo();
		expect(store.mesh?.byteLength).toBe(100);
		await new Promise((resolve) => setTimeout(resolve, 250));
		expect(store.mesh?.byteLength).toBe(100);
	});

	it("does not replay over a drag", async () => {
		const asked: string[] = [];
		mockIPC((command) => {
			asked.push(command);
			return command === "model_mesh" ? new ArrayBuffer(8) : snapshot(["a"]);
		});
		store.tryOut({ op: "edit_shape", id: "a", move_by: [1, 0, 0] });
		store.agentChanged(
			change(1, { steps: [["a"], ["a"]], difference: difference({ changed: ["a"] }) }),
		);
		await expect.poll(() => store.activity).not.toBeNull();
		expect(asked).not.toContain("replay_mesh");
	});

	it("discards only when told to, as an agent may have changed something since", async () => {
		const asked: unknown[] = [];
		let unsaved = false;
		mockIPC((command, args) => {
			if (command === "open_project") asked.push(args);
			return command === "model_mesh" ? new ArrayBuffer(8) : snapshot(["a"], unsaved);
		});
		await store.load();
		await store.openProject();
		unsaved = true;
		await store.load();
		const opening = store.openProject();
		store.answerUnsaved("discard");
		await opening;
		expect(asked).toEqual([{ discard: false }, { discard: true }]);
	});

	it("goes on watching a clip that is changed, and stops when it is gone", async () => {
		const clip = { name: "reload", duration: 1, loop: true, markers: [] };
		let clips = [clip];
		let steps = 12;
		const replayed = vi.fn();
		mockIPC((command) => {
			if (command === "model_mesh") return new ArrayBuffer(8);
			if (command === "replay_mesh") replayed();
			const frames = Array.from({ length: steps }, (_, step) => ({ at: step / 12, parts: [] }));
			if (command === "motion") return { frames, bounds: null };
			const shown = snapshot(["a"]);
			return { ...shown, project: { ...shown.project, clips } };
		});
		await store.load();
		await store.watch({ kind: "clip", name: "reload" });
		expect(store.player.playing).toBe(true);
		expect(store.player.loop).toBe(true);
		store.player.advance(500);

		steps = 24;
		const changed = difference({ clips: ["reload"] });
		store.agentChanged(change(1, { difference: changed, steps: [["a"], ["a"]] }));
		await expect.poll(() => store.player.last).toBe(23);
		expect([store.player.step, store.player.playing]).toEqual([6, true]);
		await expect.poll(() => store.activity?.text).toBe("Agent changed the clip reload");
		// What is on screen stays, so the batch is not played back.
		expect(replayed).not.toHaveBeenCalled();

		clips = [];
		store.agentChanged(change(2, { difference: changed }));
		await expect.poll(() => store.player.watched).toBeNull();
	});
});
