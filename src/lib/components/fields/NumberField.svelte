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

	async function commit(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		if (input.value !== "" && input.valueAsNumber % step === 0) await oncommit(input.valueAsNumber);
		// What the core made of it, which is the old value when it refused.
		input.value = String(value);
	}
</script>

<Input
	type="number"
	{step}
	class="h-8 px-2 tabular-nums [&::-webkit-inner-spin-button]:appearance-none"
	aria-label={label}
	{value}
	onchange={commit}
/>
