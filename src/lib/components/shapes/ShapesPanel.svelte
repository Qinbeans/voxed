<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import ChevronUp from "@lucide/svelte/icons/chevron-up";
	import Panel from "$lib/components/app/Panel.svelte";
	import { Button } from "$lib/components/ui/button";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import AddShapeMenu from "./AddShapeMenu.svelte";
	import ShapeRow from "./ShapeRow.svelte";

	const text = strings.shapes;
	const place = $derived(project.selected?.position ?? -1);
	const last = $derived(
		(project.parts.find((part) => part.name === project.activePart)?.shapes.length ?? 0) - 1,
	);

	function move(by: number) {
		if (project.selectedId)
			void project.apply({ op: "reorder_shape", id: project.selectedId, position: place + by });
	}
</script>

<Panel title={text.title} class="flex-1">
	{#snippet actions()}
		<div class="flex">
			<Button
				variant="ghost"
				size="icon-sm"
				aria-label={text.up}
				title={text.up}
				disabled={place < 1}
				onclick={() => move(-1)}
			>
				<ChevronUp />
			</Button>
			<Button
				variant="ghost"
				size="icon-sm"
				aria-label={text.down}
				title={text.down}
				disabled={place < 0 || place === last}
				onclick={() => move(1)}
			>
				<ChevronDown />
			</Button>
			<AddShapeMenu />
		</div>
	{/snippet}
	{#if project.parts.length > 1}
		{#each project.parts as part (part.name)}
			<section aria-label={part.name}>
				<h3
					class="sticky top-0 flex items-baseline justify-between gap-2 bg-background px-2 py-1.5 text-xs font-medium"
				>
					<span class="truncate">{part.name}</span>
					{#if part.on}
						<span class="shrink-0 font-normal text-muted-foreground">{text.on(part.on.part)}</span>
					{/if}
				</h3>
				{#each part.shapes as shape (shape.id)}
					<ShapeRow {shape} />
				{:else}
					<p class="px-2 pb-1 text-sm text-muted-foreground">{text.emptyPart}</p>
				{/each}
			</section>
		{/each}
	{:else}
		{#each project.shapes as shape (shape.id)}
			<ShapeRow {shape} />
		{:else}
			<p class="px-1 text-sm text-muted-foreground">{text.none}</p>
		{/each}
	{/if}
</Panel>
