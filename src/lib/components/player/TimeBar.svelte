<script lang="ts">
	import type { Clip } from "$lib/core/types";
	import { STEPS_PER_SECOND } from "$lib/stores/player.svelte";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	let { clip }: { clip: Clip } = $props();

	const text = strings.player;
	const player = project.player;
	const at = $derived(player.frame?.at ?? 0);

	/** Where on the bar a time is. The middle of its knob stops half a knob from either end. */
	function place(time: number): string {
		const share = Math.min((time * STEPS_PER_SECOND) / Math.max(player.last, 1), 1);
		return `calc(0.5rem + ${share} * (100% - 1rem))`;
	}
</script>

<div class="relative min-w-0 flex-1 self-stretch">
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
	{#each clip.markers as marker, number (number)}
		<!-- In two rows, as neighbours are often close. -->
		<div
			class={[
				"pointer-events-none absolute flex flex-col items-center text-[0.65rem] leading-none",
				marker.at <= at ? "text-foreground" : "text-muted-foreground",
			]}
			style:left={place(marker.at)}
			style:top="1rem"
		>
			<span class={["w-px bg-current", number % 2 ? "h-3.5" : "h-1"]}></span>
			<span
				class={[
					"whitespace-nowrap",
					marker.at > clip.duration * 0.85 && "-translate-x-[40%]",
					marker.at < clip.duration * 0.1 && "translate-x-[40%]",
				]}
				style:width="0"
				style:display="flex"
				style:justify-content="center"
				>{marker.name}</span
			>
		</div>
	{/each}
</div>
<span class="shrink-0 text-xs text-muted-foreground tabular-nums"
	>{text.at(at, clip.duration)}</span
>
