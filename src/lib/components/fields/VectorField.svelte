<script lang="ts">
	import type { Vec3 } from "$lib/core/types";
	import { AXES } from "$lib/core/types";
	import NumberField from "./NumberField.svelte";

	interface Props {
		label: string;
		value: Vec3;
		step?: number;
		oncommit: (value: Vec3) => Promise<boolean>;
	}
	let { label, value, step, oncommit }: Props = $props();

	const COLORS = ["text-red-400", "text-green-400", "text-blue-400"];

	function change(axis: number, to: number): Promise<boolean> {
		const next: Vec3 = [...value];
		next[axis] = to;
		return oncommit(next);
	}
</script>

<div class="grid grid-cols-3 gap-1.5">
	{#each AXES as axis, index (axis)}
		<div class="flex items-center gap-1">
			<span class={["text-xs", COLORS[index]]}>{axis}</span>
			<NumberField
				label={`${label} ${axis}`}
				value={value[index]}
				{step}
				oncommit={(to) => change(index, to)}
			/>
		</div>
	{/each}
</div>
