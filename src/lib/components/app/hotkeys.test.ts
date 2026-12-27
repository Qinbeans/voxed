import { beforeEach, expect, it, vi } from "vitest";
import type { ProjectStore } from "$lib/stores/project.svelte";
import { handleKey } from "./hotkeys";

const calls = vi.fn();
let project: ProjectStore;

beforeEach(() => {
	calls.mockClear();
	const note = (name: string) => () => calls(name);
	project = {
		asking: false,
		selectedId: "body",
		undo: note("undo"),
		redo: note("redo"),
		apply: note("apply"),
		save: note("save"),
	} as unknown as ProjectStore;
	document.body.innerHTML = "<input><div role='menu'><button>Box</button></div><canvas></canvas>";
});

function press(where: string, key: string, options: KeyboardEventInit = {}): void {
	const event = new KeyboardEvent("keydown", { key, bubbles: true, ...options });
	const listen = (heard: KeyboardEvent) => handleKey(heard, project);
	window.addEventListener("keydown", listen);
	document.querySelector(where)?.dispatchEvent(event);
	window.removeEventListener("keydown", listen);
}

it("undoes, redoes and deletes", () => {
	press("canvas", "z", { ctrlKey: true });
	press("canvas", "Z", { ctrlKey: true, shiftKey: true });
	press("canvas", "Delete");
	expect(calls.mock.calls.flat()).toEqual(["undo", "redo", "apply"]);
});

it("leaves typing alone, except to save", () => {
	press("input", "z", { ctrlKey: true });
	press("input", "Backspace");
	press("input", "s", { ctrlKey: true });
	expect(calls.mock.calls.flat()).toEqual(["save"]);
});

it("does nothing behind an open menu", () => {
	press("button", "s", { ctrlKey: true });
	press("button", "Delete");
	expect(calls).not.toHaveBeenCalled();
});
