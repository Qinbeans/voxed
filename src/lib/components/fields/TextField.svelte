<script lang="ts">
	import { Input } from "$lib/components/ui/input";

	interface Props {
		label: string;
		value: string;
		oncommit: (value: string) => Promise<unknown>;
	}
	let { label, value, oncommit }: Props = $props();

	async function commit(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		await oncommit(input.value.trim());
		input.value = value;
	}
</script>

<Input
	class="h-8 px-2"
	aria-label={label}
	autocomplete="off"
	spellcheck="false"
	{value}
	onchange={commit}
/>
