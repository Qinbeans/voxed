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
	const place = $derived(project.shapes.findIndex((shape) => shape.id === project.selectedId));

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
				disabled={place < 0 || place === project.shapes.length - 1}
				onclick={() => move(1)}
			>
				<ChevronDown />
			</Button>
			<AddShapeMenu />
		</div>
	{/snippet}
	{#each project.shapes as shape (shape.id)}
		<ShapeRow {shape} />
	{:else}
		<p class="px-1 text-sm text-muted-foreground">{text.none}</p>
	{/each}
</Panel>
