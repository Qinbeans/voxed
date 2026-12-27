<script lang="ts">
	import type { Snippet } from "svelte";

	let { label, children }: { label: string; children: Snippet } = $props();
</script>

<div class="flex flex-col gap-1">
	<span class="text-xs text-muted-foreground">{label}</span>
	{@render children()}
</div>
