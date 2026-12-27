import { toast } from "svelte-sonner";
import { describe, touched } from "$lib/core/agentChanges";
import { messageOf } from "$lib/core/errors";
import * as ipc from "$lib/core/ipc";
import type {
	AgentChange,
	Bounds,
	Motion,
	Operation,
	Shape,
	Snapshot,
	Vec3,
	Watched,
} from "$lib/core/types";
import { strings } from "$lib/strings/en";
import { Player } from "./player.svelte";

/** The answer to "Save your changes?". */
export type UnsavedAnswer = "save" | "discard" | "cancel";

/** What an agent just did, shown for a moment. */
export interface Activity {
	text: string;
	shapes: string[];
	places: Bounds[];
}

/** How long to say what an agent did, in milliseconds. */
const TELL_TIME = 4000;
/** A batch is replayed at this pace, or faster so that all of it takes no longer than this. */
const STEP_TIME = 180;
const REPLAY_TIME = 2500;
/** What a new shape gets until a colour is chosen: a mid grey in the starter palette. */
const FIRST_COLOR = "steel";

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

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
	/** What an agent just did. */
	activity = $state.raw<Activity | null>(null);
	readonly player = new Player();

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
	/** The parts with their shapes, in the project's order. */
	readonly parts = $derived.by(() => {
		const parts = this.project?.parts ?? [];
		const inside = (name: string) =>
			this.shapes.filter((shape) => (shape.part ?? parts[0].name) === name);
		return parts.map((part) => ({ ...part, shapes: inside(part.name) }));
	});
	/** Where new shapes and points go: the selected shape's part, or the one that carries all. */
	readonly activePart = $derived(
		this.selected?.part ?? this.project?.parts.find((part) => !part.on)?.name,
	);
	readonly palette = $derived(this.project?.palette ?? []);
	readonly activeColor = $derived(
		this.palette.find((color) => color.name === this.color) ??
			this.palette.find((color) => color.name === FIRST_COLOR) ??
			this.palette[0] ??
			null,
	);

	/** Requests wait for each other, so that answers arrive in the order of the questions. */
	#last: Promise<unknown> = Promise.resolve();
	#trial: Operation[] | null = null;
	#dragging = false;
	#talking = false;
	/** Changes by agents that are not on screen yet. */
	#news: AgentChange[] = [];
	/** Goes up with everything shown, which ends a replay of something older. */
	#shown = 0;
	#quiet: ReturnType<typeof setTimeout> | undefined;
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

	/** Add a shape, to the active part unless it names one, and select it. */
	async add(operation: Extract<Operation, { op: "add_shape" }>): Promise<void> {
		const part = operation.part ?? this.activePart;
		if (!(await this.apply({ ...operation, part }))) return;
		const home = this.parts.find(({ name }) => name === part) ?? this.parts[0];
		this.selectedId = home?.shapes.at(-1)?.id ?? null;
	}

	/** Rename a shape, and keep it selected. */
	async rename(id: string, newId: string): Promise<void> {
		if (await this.apply({ op: "edit_shape", id, new_id: newId })) this.selectedId = newId;
	}

	async selectAt(cell: Vec3 | null): Promise<void> {
		const id = cell && (await this.#ask(() => ipc.shapeAt(cell)));
		this.selectedId = id ?? null;
	}

	/** Show a pose or play a clip; null shows the model as it was made. */
	async watch(watched: Watched | null): Promise<void> {
		if (!watched) {
			this.player.stop();
			return;
		}
		await this.#ask(async () => {
			const motion = await ipc.motion(watched);
			const clips = watched.kind === "clip" ? this.project?.clips : undefined;
			const clip = clips?.find(({ name }) => name === watched.name);
			this.player.start(watched, motion, clip);
		});
	}

	/** Show where a drag has got to. Steps that come in faster than they are drawn are skipped. */
	tryOut(...operations: Operation[]): void {
		this.#dragging = true;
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
		this.#dragging = false;
		return this.#show(() => ipc.finishTrial(keep));
	}

	async newProject(): Promise<void> {
		const leave = await this.#leave();
		if (leave && (await this.#show(() => ipc.newProject(leave.discard)))) this.#startAfresh();
	}

	async openProject(): Promise<void> {
		const leave = await this.#leave();
		if (leave && (await this.#talk(() => ipc.openProject(leave.discard)))) this.#startAfresh();
	}

	/** Resolves to whether it was saved. */
	async save(choose = false): Promise<boolean> {
		const saved = await this.#talk(() => ipc.saveProject(choose));
		if (saved) toast.success(strings.messages.saved);
		return saved;
	}

	async exportModel(): Promise<void> {
		const exported = await this.#dialog(ipc.exportModel);
		if (exported) toast.success(strings.messages.exported(exported.file));
	}

	/** Before the project goes away: resolves to whether it may. */
	async settleUnsaved(): Promise<boolean> {
		return (await this.#leave()) !== null;
	}

	/**
	 * Null when the project is to stay. `discard` only when the person said so: an agent may
	 * change something after the question, and that is refused rather than lost.
	 */
	async #leave(): Promise<{ discard: boolean } | null> {
		if (!this.unsaved) return { discard: false };
		// Already asked, for instance by closing the window twice.
		if (this.asking) return null;
		this.asking = true;
		const answer = await new Promise<UnsavedAnswer>((resolve) => {
			this.#answer = resolve;
		});
		if (answer === "save") return (await this.save()) ? { discard: false } : null;
		return answer === "discard" ? { discard: true } : null;
	}

	answerUnsaved(answer: UnsavedAnswer): void {
		this.asking = false;
		this.#answer?.(answer);
		this.#answer = null;
	}

	#startAfresh(): void {
		this.selectedId = null;
		this.color = null;
		this.player.stop();
		this.opened++;
	}

	#queue<T>(work: () => Promise<T>): Promise<T> {
		const next = this.#last.then(work);
		this.#last = next.catch(() => {});
		return next;
	}

	/** Undefined when it failed, which the person has then been told. */
	#ask<T>(work: () => Promise<T>): Promise<T | undefined> {
		return this.#try(() => this.#queue(work));
	}

	/**
	 * Something with a file dialog. It does not hold up what agents do meanwhile, so its answer
	 * may be old by the time it comes, and the project is asked for again.
	 */
	async #talk(work: () => Promise<Snapshot | null>): Promise<boolean> {
		return (await this.#dialog(work)) ? this.#show(ipc.snapshot) : false;
	}

	/** One file dialog at a time. */
	async #dialog<T>(work: () => Promise<T>): Promise<T | undefined> {
		if (this.#talking) return undefined;
		this.#talking = true;
		await this.#last;
		const answer = await this.#try(work);
		this.#talking = false;
		return answer;
	}

	async #try<T>(work: () => Promise<T>): Promise<T | undefined> {
		try {
			return await work();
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
		this.#shown++;
		// Together, so that the panels and the 3D view never disagree.
		// A model without a triangle count is too broken up to draw; the panels still help.
		const mesh = snapshot.project.triangles === null ? null : await ipc.modelMesh();
		const motion = await this.#motionIn(snapshot);
		this.snapshot = snapshot;
		this.mesh = mesh;
		if (motion) this.player.update(motion);
		else this.player.stop();
	}

	/** What is being watched, as it is now. Null when it is gone. */
	async #motionIn({ project }: Snapshot): Promise<Motion | null> {
		const { watched } = this.player;
		if (!watched) return null;
		const { kind, name } = watched;
		const there =
			kind === "pose" ? name in project.poses : project.clips.some((c) => c.name === name);
		// An agent may remove it between the two questions; that is told next.
		return there ? ipc.motion(watched).catch(() => null) : null;
	}

	/**
	 * An agent changed the project. The panels, the view and the selection follow; where one
	 * looks from stays. Changes that come faster than they can be shown are shown together.
	 */
	agentChanged(change: AgentChange): void {
		this.#news.push(change);
		if (this.#news.length > 1) return;
		void this.#queue(() => this.#catchUp()).catch((error) => toast.error(messageOf(error)));
	}

	async #catchUp(): Promise<void> {
		// Taken before asking, as news that comes later may not be in the answer.
		const news = this.#news;
		this.#news = [];
		const snapshot = await ipc.snapshot();
		const before = this.shapes;
		const last = news[news.length - 1];
		const onScreen = news.some(({ opened }) => opened) ? null : this.mesh;
		await this.#accept(snapshot);

		for (const { opened, difference } of news) {
			if (opened) this.#startAfresh();
			const renamed = difference.renamed.find(([old]) => old === this.selectedId);
			if (renamed) this.selectedId = renamed[1];
		}
		// Nobody can follow a drag and a replay at once, and a replay would hide the drag.
		// What is being watched stays on screen too.
		if (last.steps.length > 1 && !this.#dragging && !this.player.watched) {
			void this.#replay(last, onScreen, this.#shown);
			return;
		}
		const text = describe(last);
		if (!text) return;
		const gone = new Set(news.flatMap(({ difference }) => difference.removed));
		const places = before.filter(({ id }) => gone.has(id)).map(({ bounds }) => bounds);
		this.#tell(text, news.flatMap(touched), last.opened ? [] : places);
	}

	/**
	 * Show a batch being built, although it is all there already. Ends as soon as there is
	 * anything newer to show.
	 */
	async #replay(change: AgentChange, start: ArrayBuffer | null, shown: number): Promise<void> {
		const end = this.mesh;
		const time = Math.min(STEP_TIME, REPLAY_TIME / change.steps.length);
		this.mesh = start;
		try {
			for (const [step, shapes] of change.steps.entries()) {
				if (step > 0) await pause(time);
				const mesh = await ipc.replayMesh(change.number, step);
				if (this.#shown !== shown) return;
				if (!mesh) break;
				this.mesh = mesh;
				this.#tell(describe(change) ?? "", shapes);
			}
		} catch (error) {
			console.error(error);
		}
		if (this.#shown === shown) this.mesh = end;
	}

	#tell(text: string, shapes: string[], gone: Bounds[] = []): void {
		const places = this.shapes.filter(({ id }) => shapes.includes(id)).map(({ bounds }) => bounds);
		this.activity = { text, shapes, places: [...places, ...gone] };
		clearTimeout(this.#quiet);
		this.#quiet = setTimeout(() => {
			this.activity = null;
		}, TELL_TIME);
	}
}

export const project = new ProjectStore();
