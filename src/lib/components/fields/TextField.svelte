<script lang="ts">
	import { Input } from "$lib/components/ui/input";

	interface Props {
		label: string;
		value: string;
		oncommit: (value: string) => Promise<unknown>;
	}
	let { label, value, oncommit }: Props = $props();

	/** What is being typed. An agent changing the value meanwhile does not wipe it. */
	let typed = $state<string | null>(null);

	let committing = false;

	async function commit(event: Event) {
		committing = true;
		const input = event.currentTarget as HTMLInputElement;
		await oncommit(input.value.trim());
		committing = false;
		typed = null;
		input.value = value;
	}

	/** Without a commit, because it was typed back to what it was, the value shows again. */
	function leave() {
		if (!committing) typed = null;
	}
</script>

<Input
	class="h-8 px-2"
	aria-label={label}
	autocomplete="off"
	spellcheck="false"
	value={typed ?? value}
	oninput={(event) => {
		typed = event.currentTarget.value;
	}}
	onchange={commit}
	onblur={leave}
/>
