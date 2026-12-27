<script lang="ts">
	import Box from "@lucide/svelte/icons/box";
	import Circle from "@lucide/svelte/icons/circle";
	import Cone from "@lucide/svelte/icons/cone";
	import Cylinder from "@lucide/svelte/icons/cylinder";
	import Grid from "@lucide/svelte/icons/grid-3x3";
	import Slash from "@lucide/svelte/icons/slash";
	import Triangle from "@lucide/svelte/icons/triangle-right";
	import type { Kind } from "$lib/core/types";

	let { kind }: { kind: Kind } = $props();

	const ICONS: Record<Kind, typeof Box> = {
		box: Box,
		sphere: Circle,
		cylinder: Cylinder,
		cone: Cone,
		wedge: Triangle,
		line: Slash,
		voxels: Grid,
	};
	const Icon = $derived(ICONS[kind]);
</script>

<Icon class="size-4 shrink-0 text-muted-foreground" />
