<script lang="ts">
	import Plus from "@lucide/svelte/icons/plus";
	import { buttonVariants } from "$lib/components/ui/button";
	import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
	import { ADDABLE, newShape } from "$lib/core/newShapes";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import KindIcon from "./KindIcon.svelte";
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={buttonVariants({ variant: "ghost", size: "icon-sm" })}
		aria-label={strings.shapes.add}
		title={strings.shapes.add}
		disabled={!project.activeColor}
	>
		<Plus />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="outline-none">
		{#each ADDABLE as kind (kind)}
			<DropdownMenu.Item
				onSelect={() => {
					const color = project.activeColor?.name;
					if (color) void project.add(newShape(kind, color, project.project?.model.bounds ?? null));
				}}
			>
				<KindIcon {kind} />{strings.kinds[kind]}
			</DropdownMenu.Item>
		{/each}
	</DropdownMenu.Content>
</DropdownMenu.Root>
