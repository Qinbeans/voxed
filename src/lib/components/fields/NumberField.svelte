<script lang="ts">
	import { Input } from "$lib/components/ui/input";

	interface Props {
		label: string;
		value: number;
		/** The smallest difference that counts; voxels come whole. */
		step?: number;
		/** Resolves to whether the new value was taken. */
		oncommit: (value: number) => Promise<boolean>;
	}
	let { label, value, step = 1, oncommit }: Props = $props();

	/** What is being typed. An agent changing the value meanwhile does not wipe it. */
	let typed = $state<string | null>(null);

	let committing = false;

	async function commit(event: Event) {
		committing = true;
		const input = event.currentTarget as HTMLInputElement;
		if (input.value !== "" && input.valueAsNumber % step === 0) await oncommit(input.valueAsNumber);
		committing = false;
		typed = null;
		// What the core made of it, which is the old value when it refused.
		input.value = String(value);
	}

	/** Without a commit, because it was typed back to what it was, the value shows again. */
	function leave() {
		if (!committing) typed = null;
	}
</script>

<Input
	type="number"
	{step}
	class="h-8 px-2 tabular-nums [&::-webkit-inner-spin-button]:appearance-none"
	aria-label={label}
	value={typed ?? value}
	oninput={(event) => {
		typed = event.currentTarget.value;
	}}
	onchange={commit}
	onblur={leave}
/>
