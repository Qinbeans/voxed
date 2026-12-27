import { toast } from "svelte-sonner";
import { messageOf } from "$lib/core/errors";
import * as ipc from "$lib/core/ipc";
import type { Operation, Shape, Snapshot, Vec3 } from "$lib/core/types";
import { strings } from "$lib/strings/en";

/** The answer to "Save your changes?". */
export type UnsavedAnswer = "save" | "discard" | "cancel";

/**
 * What the Rust side last said about the project, and which shape is selected. It asks for
 * changes and shows what comes back; it never works out a result itself.
 */
export class ProjectStore {
	snapshot = $state.raw<Snapshot | null>(null);
	/** The model for the 3D view, as raw buffers. */
	mesh = $state.raw<ArrayBuffer | null>(null);
	selectedId = $state<string | null>(null);
	/** The colour new shapes get. */
	color = $state<string | null>(null);
	/** Whether the question about unsaved changes is on screen. */
	asking = $state(false);
	/** Goes up when another project is shown, so that the view can fit it. */
	opened = $state(0);

	readonly project = $derived(this.snapshot?.project ?? null);
	/** Whether there is work to lose. A new project without a single change has none. */
	readonly unsaved = $derived.by(() => {
		const { unsaved_changes = false, undo_steps = 0, redo_steps = 0 } = this.project ?? {};
		return unsaved_changes && undo_steps + redo_steps > 0;
	});
	readonly shapes = $derived(this.snapshot?.shapes ?? []);
	readonly selected = $derived<Shape | null>(
		this.shapes.find((shape) => shape.id === this.selectedId) ?? null,
	);
	readonly palette = $derived(this.project?.palette ?? []);
	readonly activeColor = $derived(
		this.palette.find((color) => color.name === this.color) ?? this.palette[0] ?? null,
	);

	/** Requests wait for each other, so that answers arrive in the order of the questions. */
	#last: Promise<unknown> = Promise.resolve();
	#trial: Operation[] | null = null;
	#answer: ((answer: UnsavedAnswer) => void) | null = null;

	async load(): Promise<void> {
		if (await this.#show(ipc.snapshot)) this.opened++;
	}

	/** Make changes as one undo step. Resolves to whether it worked; a person is told if not. */
	apply(...operations: Operation[]): Promise<boolean> {
		return this.#show(() => ipc.apply(operations));
	}

	undo(): Promise<boolean> {
		return this.#show(ipc.undo);
	}

	redo(): Promise<boolean> {
		return this.#show(ipc.redo);
	}

	/** Add a shape and select it. */
	async add(operation: Extract<Operation, { op: "add_shape" }>): Promise<void> {
		if (await this.apply(operation)) this.selectedId = this.shapes.at(-1)?.id ?? null;
	}

	/** Rename a shape, and keep it selected. */
	async rename(id: string, newId: string): Promise<void> {
		if (await this.apply({ op: "edit_shape", id, new_id: newId })) this.selectedId = newId;
	}

	async selectAt(cell: Vec3 | null): Promise<void> {
		const id = cell && (await this.#ask(() => ipc.shapeAt(cell)));
		this.selectedId = id ?? null;
	}

	/** Show where a drag has got to. Steps that come in faster than they are drawn are skipped. */
	tryOut(...operations: Operation[]): void {
		const waiting = this.#trial !== null;
		this.#trial = operations;
		if (waiting) return;
		void this.#queue(async () => {
			const latest = this.#trial;
			this.#trial = null;
			if (!latest) return;
			try {
				await this.#accept(await ipc.tryOut(latest));
			} catch {
				// Dragged past what is allowed: the last step that worked stays on screen.
			}
		});
	}

	finishTrial(keep: boolean): Promise<boolean> {
		return this.#show(() => ipc.finishTrial(keep));
	}

	async newProject(): Promise<void> {
		if (!(await this.settleUnsaved())) return;
		if (await this.#show(() => ipc.newProject(true))) this.#startAfresh();
	}

	async openProject(): Promise<void> {
		if (!(await this.settleUnsaved())) return;
		if (await this.#show(() => ipc.openProject(true))) this.#startAfresh();
	}

	/** Resolves to whether it was saved. */
	async save(choose = false): Promise<boolean> {
		const saved = await this.#show(() => ipc.saveProject(choose));
		if (saved) toast.success(strings.messages.saved);
		return saved;
	}

	async exportModel(): Promise<void> {
		const exported = await this.#ask(ipc.exportModel);
		if (exported) toast.success(strings.messages.exported(exported.file));
	}

	/** Before the project goes away: resolves to whether it may. */
	async settleUnsaved(): Promise<boolean> {
		if (!this.unsaved) return true;
		// Already asked, for instance by closing the window twice.
		if (this.asking) return false;
		this.asking = true;
		const answer = await new Promise<UnsavedAnswer>((resolve) => {
			this.#answer = resolve;
		});
		if (answer === "save") return this.save();
		return answer === "discard";
	}

	answerUnsaved(answer: UnsavedAnswer): void {
		this.asking = false;
		this.#answer?.(answer);
		this.#answer = null;
	}

	#startAfresh(): void {
		this.selectedId = null;
		this.color = null;
		this.opened++;
	}

	#queue<T>(work: () => Promise<T>): Promise<T> {
		const next = this.#last.then(work);
		this.#last = next.catch(() => {});
		return next;
	}

	/** Undefined when it failed, which the person has then been told. */
	async #ask<T>(work: () => Promise<T>): Promise<T | undefined> {
		try {
			return await this.#queue(work);
		} catch (error) {
			toast.error(messageOf(error));
			return undefined;
		}
	}

	/** False when it failed or a dialog was cancelled. */
	async #show(work: () => Promise<Snapshot | null>): Promise<boolean> {
		const shown = await this.#ask(async () => {
			const snapshot = await work();
			if (snapshot) await this.#accept(snapshot);
			return snapshot !== null;
		});
		return shown ?? false;
	}

	async #accept(snapshot: Snapshot): Promise<void> {
		// Together, so that the panels and the 3D view never disagree.
		// A model without a triangle count is too broken up to draw; the panels still help.
		const mesh = snapshot.project.triangles === null ? null : await ipc.modelMesh();
		this.snapshot = snapshot;
		this.mesh = mesh;
	}
}

export const project = new ProjectStore();
