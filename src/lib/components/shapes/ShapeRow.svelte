<script lang="ts">
	import type { Shape } from "$lib/core/types";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import KindIcon from "./KindIcon.svelte";

	let { shape }: { shape: Shape } = $props();

	const selected = $derived(shape.id === project.selectedId);
	const idle = $derived(shape.changed_voxels === 0);
	const byAgent = $derived(project.activity?.shapes.includes(shape.id) ?? false);
	/** Shapes that cut have no colour. */
	const swatch = $derived(project.palette.find(({ name }) => name === shape.color)?.color);

	let row: HTMLButtonElement;
	// It may have been selected in the 3D view, out of sight here.
	$effect(() => {
		if (selected) row.scrollIntoView({ block: "nearest" });
	});
</script>

<button
	bind:this={row}
	type="button"
	class={[
		"flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring",
		"transition-colors duration-700",
		selected && "bg-muted font-medium",
		byAgent && "bg-primary/25 duration-0",
	]}
	aria-pressed={selected}
	title={idle ? strings.shapes.noEffect : undefined}
	onclick={() => {
		project.selectedId = shape.id;
	}}
>
	<KindIcon kind={shape.kind} />
	<span class={["min-w-0 flex-1 truncate", idle && "opacity-50"]}>{shape.id}</span>
	{#if shape.mode !== "add"}
		<span class="text-xs text-muted-foreground">{strings.modes[shape.mode]}</span>
	{/if}
	<span
		class={["size-3.5 shrink-0 rounded-sm border", !swatch && "border-dashed"]}
		style:background-color={swatch}
	></span>
</button>
