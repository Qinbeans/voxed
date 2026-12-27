<script lang="ts">
	import FilePlus from "@lucide/svelte/icons/file-plus";
	import FolderOpen from "@lucide/svelte/icons/folder-open";
	import PackageCheck from "@lucide/svelte/icons/package-check";
	import Redo from "@lucide/svelte/icons/redo-2";
	import Save from "@lucide/svelte/icons/save";
	import Undo from "@lucide/svelte/icons/undo-2";
	import AgentsButton from "$lib/components/agents/AgentsButton.svelte";
	import { Button } from "$lib/components/ui/button";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	const text = strings.toolbar;
	const shown = $derived(project.project);
</script>

<header class="flex h-12 shrink-0 items-center gap-1 border-b px-2">
	<Button variant="ghost" size="sm" title="Ctrl+N" onclick={() => project.newProject()}>
		<FilePlus />{text.new}
	</Button>
	<Button variant="ghost" size="sm" title="Ctrl+O" onclick={() => project.openProject()}>
		<FolderOpen />{text.open}
	</Button>
	<Button variant="ghost" size="sm" title="Ctrl+S" onclick={() => project.save()}>
		<Save />{text.save}
	</Button>
	<Button variant="ghost" size="sm" title="Ctrl+Shift+S" onclick={() => project.save(true)}>
		{text.saveAs}
	</Button>
	<Button variant="ghost" size="sm" onclick={() => project.exportModel()}>
		<PackageCheck />{text.export}
	</Button>
	<div class="mx-1 h-5 w-px bg-border"></div>
	<Button
		variant="ghost"
		size="icon-sm"
		title={`${text.undo} (Ctrl+Z)`}
		aria-label={text.undo}
		disabled={!shown?.undo_steps}
		onclick={() => project.undo()}
	>
		<Undo />
	</Button>
	<Button
		variant="ghost"
		size="icon-sm"
		title={`${text.redo} (Ctrl+Shift+Z)`}
		aria-label={text.redo}
		disabled={!shown?.redo_steps}
		onclick={() => project.redo()}
	>
		<Redo />
	</Button>
	<div class="mx-1 h-5 w-px bg-border"></div>
	<AgentsButton />
	{#if shown}
		<div class="ml-auto flex items-baseline gap-3 pr-2 text-sm">
			<span class="font-medium">{shown.name}{project.unsaved ? " ●" : ""}</span>
			<span class="text-xs text-muted-foreground tabular-nums">
				{#if shown.model.size}
					{text.size(...shown.model.size)}
					· {text.counts(shown.model.voxels, shown.triangles)}
				{:else}
					{text.empty}
				{/if}
			</span>
		</div>
	{/if}
</header>
