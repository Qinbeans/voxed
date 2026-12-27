<script lang="ts">
	import Field from "$lib/components/fields/Field.svelte";
	import NumberField from "$lib/components/fields/NumberField.svelte";
	import VectorField from "$lib/components/fields/VectorField.svelte";
	import { Switch } from "$lib/components/ui/switch";
	import type { Repeat } from "$lib/core/types";
	import { strings } from "$lib/strings/en";

	interface Props {
		repeat: Repeat | undefined;
		/** A count of 1 turns it off. */
		oncommit: (repeat: Repeat) => Promise<boolean>;
	}
	let { repeat, oncommit }: Props = $props();

	const text = strings.settings;
</script>

<div class="flex flex-col gap-2">
	<div class="flex items-center gap-2 text-xs text-muted-foreground">
		<Switch
			size="sm"
			aria-label={text.repeat}
			bind:checked={
				() => repeat !== undefined,
				(on) => oncommit({ count: on ? 2 : 1, step: [0, 0, 2] })
			}
		/>
		{text.repeat}
	</div>
	{#if repeat}
		<Field label={text.count}>
			<NumberField
				label={text.count}
				value={repeat.count}
				oncommit={(count) => oncommit({ count, step: repeat.step })}
			/>
		</Field>
		<Field label={text.step}>
			<VectorField
				label={text.step}
				value={repeat.step}
				oncommit={(step) => oncommit({ count: repeat.count, step })}
			/>
		</Field>
	{/if}
</div>
