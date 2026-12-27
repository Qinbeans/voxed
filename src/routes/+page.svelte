<script lang="ts">
	import { getCurrentWindow } from "@tauri-apps/api/window";
	import { onMount } from "svelte";
	import { handleKey } from "$lib/components/app/hotkeys";
	import Toolbar from "$lib/components/app/Toolbar.svelte";
	import UnsavedDialog from "$lib/components/app/UnsavedDialog.svelte";
	import PaletteBar from "$lib/components/palette/PaletteBar.svelte";
	import PlayerBar from "$lib/components/player/PlayerBar.svelte";
	import PointsPanel from "$lib/components/points/PointsPanel.svelte";
	import SettingsPanel from "$lib/components/settings/SettingsPanel.svelte";
	import ShapesPanel from "$lib/components/shapes/ShapesPanel.svelte";
	import Viewport from "$lib/components/viewport/Viewport.svelte";
	import { onAgentChange } from "$lib/core/ipc";
	import { agents } from "$lib/stores/agents.svelte";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	onMount(() => {
		// Listening first, so that nothing is missed in between.
		const deaf = onAgentChange((change) => project.agentChanged(change));
		void deaf.then(() => project.load());
		void agents.load();
		const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
			if (!(await project.settleUnsaved())) event.preventDefault();
		});
		return () => {
			void unlisten.then((stop) => stop());
			void deaf.then((stop) => stop());
		};
	});

	$effect(() => {
		const shown = project.project;
		if (shown) void getCurrentWindow().setTitle(strings.windowTitle(shown.name, project.unsaved));
	});
</script>

<svelte:window
	onkeydown={(event) => {
		if (handleKey(event, project)) event.preventDefault();
	}}
/>

<div class="flex h-screen flex-col overflow-hidden">
	<Toolbar />
	<main class="flex min-h-0 flex-1">
		<aside class="flex w-60 shrink-0 flex-col border-r">
			<ShapesPanel />
			<PointsPanel />
		</aside>
		<div class="flex min-w-0 flex-1 flex-col">
			<Viewport />
			<PlayerBar />
			<PaletteBar />
		</div>
		<aside class="flex w-72 shrink-0 flex-col border-l">
			<SettingsPanel />
		</aside>
	</main>
</div>
<UnsavedDialog />
