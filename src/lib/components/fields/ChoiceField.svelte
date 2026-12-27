<script lang="ts" generics="T extends string">
	import * as Select from "$lib/components/ui/select";

	interface Props {
		label: string;
		value: T;
		options: readonly { value: T; label: string }[];
		onpick: (value: T) => unknown;
	}
	let { label, value, options, onpick }: Props = $props();

	const shown = $derived(options.find((option) => option.value === value)?.label ?? value);
</script>

<Select.Root
	type="single"
	bind:value={() => value, (picked) => picked !== value && onpick(picked as T)}
>
	<Select.Trigger size="sm" class="w-full" aria-label={label}>{shown}</Select.Trigger>
	<Select.Content>
		{#each options as option (option.value)}
			<Select.Item value={option.value} label={option.label} />
		{/each}
	</Select.Content>
</Select.Root>
