<script lang="ts">
	import type { Snippet } from "svelte";

	interface Props {
		title: string;
		class?: string;
		/** Buttons beside the title. */
		actions?: Snippet;
		children: Snippet;
	}
	let { title, class: className, actions, children }: Props = $props();
</script>

<section class={["flex min-h-0 flex-col", className]} aria-label={title}>
	<header class="flex h-10 shrink-0 items-center justify-between pr-2 pl-3">
		<h2 class="text-sm font-medium">{title}</h2>
		{@render actions?.()}
	</header>
	<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-2">{@render children()}</div>
</section>
