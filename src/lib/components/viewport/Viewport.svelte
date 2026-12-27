<script lang="ts">
	import Bot from "@lucide/svelte/icons/bot";
	import { onMount, untrack } from "svelte";
	import { fade } from "svelte/transition";
	import { Button } from "$lib/components/ui/button";
	import type { Shape } from "$lib/core/types";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import type { ViewName } from "$lib/view/angles";
	import { dragOperation } from "$lib/view/drag";
	import { ModelView } from "$lib/view/scene";

	const VIEWS: ViewName[] = ["front", "right", "top", "threeQuarter"];

	let canvas: HTMLCanvasElement;
	let view = $state.raw<ModelView | null>(null);
	let failed = $state(false);
	/** A preview of the game's look. It is only about drawing, so nothing else knows of it. */
	let ps1 = $state(false);
	/** The shape as it was when the drag began, which is what movement counts from. */
	let dragged: Shape | null = null;

	onMount(() => {
		try {
			view = new ModelView(canvas, {
				pick: (cell) => void project.selectAt(cell),
				drag: (handle, moved, axes) => {
					dragged ??= project.selected;
					if (dragged) project.tryOut(dragOperation(dragged, handle, moved, axes));
				},
				dragEnd: (keep) => {
					if (dragged) void project.finishTrial(keep);
					dragged = null;
				},
			});
		} catch (error) {
			console.error(error);
			failed = true;
		}
		return () => view?.dispose();
	});

	$effect(() => view?.setModel(project.mesh, project.project?.model.bounds ?? null));
	$effect(() =>
		view?.setPlaces(project.player.frame?.parts ?? null, project.player.motion?.bounds ?? null),
	);
	$effect(() => view?.setSelection(project.selected));
	$effect(() => view?.setPs1(ps1));
	$effect(() => view?.setPoints(project.project?.points ?? []));
	$effect(() => {
		if (project.activity) view?.flash(project.activity.places);
	});
	$effect(() => {
		// Another project, so look at it afresh; edits leave the view where it is.
		if (project.opened) untrack(() => view?.begin(project.project?.unsaved_changes ?? false));
	});

	/** Escape during a drag takes it back, and does nothing else. */
	function onkeydown(event: KeyboardEvent) {
		if (event.key === "Escape" && view?.cancelDrag()) event.stopImmediatePropagation();
	}
</script>

<svelte:window onkeydowncapture={onkeydown} />

<div class="relative min-h-0 min-w-0 flex-1">
	<canvas bind:this={canvas} class="absolute inset-0 size-full touch-none outline-none"></canvas>
	{#if failed}
		<p class="absolute inset-0 flex items-center justify-center p-6 text-sm">
			{strings.view.noWebgl}
		</p>
	{:else}
		<div class="absolute top-2 left-2 flex gap-1">
			{#each VIEWS as name (name)}
				<Button variant="secondary" size="xs" onclick={() => view?.look(name)}>
					{strings.view[name]}
				</Button>
			{/each}
			<Button variant="secondary" size="xs" onclick={() => view?.look(null)}>
				{strings.view.fit}
			</Button>
			<Button
				variant={ps1 ? "default" : "secondary"}
				size="xs"
				class="ml-2"
				title={strings.view.ps1Title}
				aria-pressed={ps1}
				onclick={() => (ps1 = !ps1)}
			>
				{strings.view.ps1}
			</Button>
		</div>
		{#if project.activity}
			<p
				class="pointer-events-none absolute bottom-2 left-2 flex max-w-[80%] items-center gap-1.5 rounded-md bg-background/80 px-2 py-1 text-xs"
				role="status"
				transition:fade={{ duration: 200 }}
			>
				<Bot class="size-3.5 shrink-0 text-primary" />
				<span class="truncate">{project.activity.text}</span>
			</p>
		{/if}
	{/if}
</div>
