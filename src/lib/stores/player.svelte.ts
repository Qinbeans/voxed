import type { Clip, Motion, Watched } from "$lib/core/types";

/** As many as the Rust side works out, and as in the game. */
export const STEPS_PER_SECOND = 12;
export type Speed = "1" | "0.5" | "0.25";

/** The pose or clip that is being watched. It only watches: agents make them. */
export class Player {
	watched = $state.raw<Watched | null>(null);
	motion = $state.raw<Motion | null>(null);
	/** The step that is shown. */
	step = $state(0);
	playing = $state(false);
	loop = $state(false);
	speed = $state<Speed>("1");

	readonly last = $derived(Math.max((this.motion?.frames.length ?? 1) - 1, 0));
	readonly frame = $derived(this.motion?.frames[this.step] ?? null);

	/** Time that has passed since the step came on, in steps. */
	#since = 0;

	/** Start watching something. A clip plays at once. */
	start(watched: Watched, motion: Motion, clip: Clip | undefined): void {
		this.watched = watched;
		this.motion = motion;
		this.loop = clip?.loop ?? false;
		this.playing = clip !== undefined;
		this.#go(0);
	}

	/** An agent changed it, or the model: go on from where it is. */
	update(motion: Motion): void {
		this.motion = motion;
		this.step = Math.min(this.step, this.last);
	}

	/** Back to the model as it was made. */
	stop(): void {
		this.watched = null;
		this.motion = null;
		this.playing = false;
		this.#go(0);
	}

	toggle(): void {
		if (!this.playing && this.step === this.last) this.#go(0);
		this.playing = !this.playing;
	}

	/** Look at one step, and stay there. */
	seek(step: number): void {
		this.playing = false;
		this.#go(Math.min(Math.max(step, 0), this.last));
	}

	/** Some time passed, in milliseconds. */
	advance(time: number): void {
		if (!this.playing) return;
		this.#since += (time / 1000) * STEPS_PER_SECOND * Number(this.speed);
		const steps = Math.floor(this.#since);
		if (steps === 0) return;
		this.#since -= steps;
		const next = this.step + steps;
		if (next <= this.last) this.step = next;
		else if (this.loop) this.step = next % (this.last + 1);
		else this.seek(this.last);
	}

	#go(step: number): void {
		this.step = step;
		this.#since = 0;
	}
}
