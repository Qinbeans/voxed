<script lang="ts">
	import NumberField from "$lib/components/fields/NumberField.svelte";
	import { Switch } from "$lib/components/ui/switch";
	import type { Axis, Mirror, Shape } from "$lib/core/types";
	import { AXES } from "$lib/core/types";
	import { strings } from "$lib/strings/en";

	interface Props {
		shape: Shape;
		oncommit: (mirror: Mirror) => Promise<boolean>;
	}
	let { shape, oncommit }: Props = $props();

	const mirror = $derived(shape.mirror ?? {});

	function change(axis: Axis, plane: number | undefined): Promise<boolean> {
		const next: Mirror = { ...mirror };
		if (plane === undefined) delete next[axis];
		else next[axis] = plane;
		return oncommit(next);
	}
</script>

<div class="grid grid-cols-3 gap-2">
	{#each AXES as axis (axis)}
		<div class="flex flex-col gap-1.5">
			<div class="flex items-center gap-1.5 text-xs">
				<Switch
					size="sm"
					aria-label={`${strings.settings.mirror} ${axis}`}
					bind:checked={() => mirror[axis] !== undefined, (on) => change(axis, on ? 0 : undefined)}
				/>
				{axis}
			</div>
			{#if mirror[axis] !== undefined}
				<NumberField
					label={`${strings.settings.mirror} ${axis} =`}
					value={mirror[axis] ?? 0}
					oncommit={(to) => change(axis, to)}
				/>
			{/if}
		</div>
	{/each}
</div>
