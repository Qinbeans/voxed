import type { ProjectStore } from "$lib/stores/project.svelte";

const typing = (target: EventTarget | null) =>
	target instanceof HTMLElement && target.closest("input, textarea") !== null;

/** Whether a menu, list or dialog is open, which then has the keyboard to itself. */
const busy = (target: EventTarget | null) =>
	target instanceof HTMLElement &&
	target.closest("[role=menu], [role=listbox], [role=dialog]") !== null;

/** Whether the key did something. */
export function handleKey(event: KeyboardEvent, project: ProjectStore): boolean {
	if (project.asking || event.altKey || busy(event.target)) return false;
	const key = event.key.toLowerCase();
	if (event.ctrlKey) {
		if (key === "s") void project.save(event.shiftKey);
		else if (key === "o") void project.openProject();
		else if (key === "n") void project.newProject();
		// In a text box these undo the typing.
		else if (typing(event.target)) return false;
		else if (key === "y" || (key === "z" && event.shiftKey)) void project.redo();
		else if (key === "z") void project.undo();
		else return false;
		return true;
	}
	if (typing(event.target)) return false;
	if (key === "escape") project.selectedId = null;
	else if ((key === "delete" || key === "backspace") && project.selectedId)
		void project.apply({ op: "remove_shape", id: project.selectedId });
	else return false;
	return true;
}
