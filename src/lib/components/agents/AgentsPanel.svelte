<script lang="ts">
	import Copy from "@lucide/svelte/icons/copy";
	import Eye from "@lucide/svelte/icons/eye";
	import EyeOff from "@lucide/svelte/icons/eye-off";
	import RefreshCw from "@lucide/svelte/icons/refresh-cw";
	import { toast } from "svelte-sonner";
	import { Button } from "$lib/components/ui/button";
	import { Switch } from "$lib/components/ui/switch";
	import { claudeCommand, mcpJson } from "$lib/core/agentSettings";
	import { messageOf } from "$lib/core/errors";
	import { agents } from "$lib/stores/agents.svelte";
	import { strings } from "$lib/strings/en";

	const text = strings.agents;
	/** Hidden at first, as somebody may be watching the screen. */
	let shown = $state(false);

	const token = $derived(agents.status?.token ?? "");
	const url = $derived(agents.status?.url ?? null);

	async function copy(settings: string) {
		try {
			await navigator.clipboard.writeText(settings);
			toast.success(text.copied);
		} catch (error) {
			toast.error(messageOf(error));
		}
	}

	async function renew() {
		if (await agents.renewToken()) toast.success(text.renewed);
	}
</script>

<div class="flex items-center justify-between gap-3">
	<span class="font-medium">{agents.on ? text.on : text.off}</span>
	<Switch aria-label={text.on} bind:checked={() => agents.on, (on) => void agents.switch(on)} />
</div>
<p class="text-xs text-muted-foreground">{text.about}</p>
{#if url}
	<dl class="grid grid-cols-[auto_1fr_auto] items-center gap-x-3 gap-y-1 text-xs">
		<dt class="text-muted-foreground">{text.address}</dt>
		<dd class="col-span-2 font-mono select-text">{url}</dd>
		<dt class="text-muted-foreground">{text.token}</dt>
		<dd class={["font-mono break-all", shown && "select-text"]}>
			{shown ? token : "•".repeat(16)}
		</dd>
		<Button
			variant="ghost"
			size="icon-xs"
			aria-label={shown ? text.hide : text.show}
			title={shown ? text.hide : text.show}
			onclick={() => {
				shown = !shown;
			}}
		>
			{#if shown}
				<EyeOff />
			{:else}
				<Eye />
			{/if}
		</Button>
	</dl>
	{#if !agents.status?.usual}
		<p class="text-xs text-muted-foreground">{text.elsewhere}</p>
	{/if}
	<Button size="sm" onclick={() => copy(claudeCommand({ url, token }))}>
		<Copy />{text.copyCommand}
	</Button>
	<div class="grid grid-cols-2 gap-2">
		<Button variant="outline" size="sm" onclick={() => copy(mcpJson({ url, token }))}>
			<Copy />{text.copyJson}
		</Button>
		<Button variant="outline" size="sm" onclick={renew}><RefreshCw />{text.renew}</Button>
	</div>
{/if}
