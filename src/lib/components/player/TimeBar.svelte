<script lang="ts">
	import type { Clip } from "$lib/core/types";
	import { STEPS_PER_SECOND } from "$lib/stores/player.svelte";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import { placeNames, ROWS } from "./markers";

	let { clip }: { clip: Clip } = $props();

	/** Pixels: the bar's knob, a row of names, and the letters in it. */
	const KNOB = 16;
	const ROW = 12;
	const LETTERS = 10;

	const text = strings.player;
	const player = project.player;
	const at = $derived(player.frame?.at ?? 0);

	let bar = $state<HTMLElement>();
	let width = $state(0);
	const pen = document.createElement("canvas").getContext("2d");

	const marks = $derived.by(() => {
		if (pen && bar) pen.font = `${LETTERS}px ${getComputedStyle(bar).fontFamily}`;
		const marks = clip.markers.map(({ name, at }) => ({
			name,
			at,
			x: place(at),
			width: Math.ceil(pen?.measureText(name).width ?? name.length * LETTERS),
		}));
		const names = placeNames(marks, width);
		return marks.map((mark, number) => ({ ...mark, shown: names[number] }));
	});
	// Always the same, so that the model does not jump when an agent changes the markers.
	const height = $derived(KNOB + (marks.length > 0 ? 4 + ROWS * ROW : 0));

	/** Where on the bar a time is. The middle of its knob stops half a knob from either end. */
	function place(time: number): number {
		const share = Math.min((time * STEPS_PER_SECOND) / Math.max(player.last, 1), 1);
		return Math.round(KNOB / 2 + share * (width - KNOB));
	}
</script>

<div class="relative" style:height="{height}px" bind:this={bar} bind:clientWidth={width}>
	<input
		type="range"
		class="absolute inset-x-0 top-0 m-0 h-4 w-full cursor-pointer accent-primary"
		min="0"
		max={player.last}
		step="1"
		value={player.step}
		aria-label={text.time}
		aria-valuetext={text.at(at, clip.duration)}
		oninput={(event) => player.seek(event.currentTarget.valueAsNumber)}
	>
	{#each marks as { name, at: time, x, shown }, number (number)}
		<div
			class={[
				"pointer-events-none leading-none whitespace-nowrap",
				time <= at ? "text-foreground" : "text-muted-foreground",
			]}
			style:font-size="{LETTERS}px"
		>
			<span
				class="absolute w-px bg-current"
				style:left="{x}px"
				style:top="{KNOB}px"
				style:height="{shown ? (shown.row + 1) * ROW : 4}px"
			></span>
			{#if shown}
				<span
					class="absolute"
					style:left="{shown.left}px"
					style:top="{KNOB + 2 + shown.row * ROW}px"
					>{name}</span
				>
			{/if}
		</div>
	{/each}
</div>
