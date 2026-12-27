<script lang="ts">
	import Bot from "@lucide/svelte/icons/bot";
	import { buttonVariants } from "$lib/components/ui/button";
	import * as Popover from "$lib/components/ui/popover";
	import { agents } from "$lib/stores/agents.svelte";
	import { strings } from "$lib/strings/en";
	import AgentsPanel from "./AgentsPanel.svelte";

	const text = strings.agents;
	const label = $derived(agents.on ? text.on : text.off);
</script>

<Popover.Root>
	<Popover.Trigger
		class={buttonVariants({ variant: "ghost", size: "sm" })}
		aria-label={label}
		title={label}
	>
		<Bot />{text.title}
		<span
			class={["size-2 rounded-full", agents.on ? "bg-primary" : "border border-muted-foreground"]}
		></span>
	</Popover.Trigger>
	<Popover.Content align="start" class="w-96 gap-3">
		<AgentsPanel />
	</Popover.Content>
</Popover.Root>
