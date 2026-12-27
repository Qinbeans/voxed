<script lang="ts">
	import ChoiceField from "$lib/components/fields/ChoiceField.svelte";
	import Field from "$lib/components/fields/Field.svelte";
	import NumberField from "$lib/components/fields/NumberField.svelte";
	import type { Shape, ShapeChanges } from "$lib/core/types";
	import { strings } from "$lib/strings/en";

	interface Props {
		shape: Shape;
		oncommit: (changes: ShapeChanges) => Promise<boolean>;
	}
	let { shape, oncommit }: Props = $props();

	const text = strings.settings;
	const SECTIONS = (["round", "box"] as const).map((value) => ({
		value,
		label: strings.sections[value],
	}));
	const section = $derived(shape.section ?? "round");
	const thickness = $derived(shape.thickness ?? 1);
	const sides = $derived<[number, number]>(
		typeof thickness === "number" ? [thickness, thickness] : thickness,
	);
</script>

<div class="grid grid-cols-2 gap-2">
	<Field label={text.section}>
		<ChoiceField
			label={text.section}
			value={section}
			options={SECTIONS}
			onpick={(picked) => oncommit({ section: picked, thickness: sides[0] })}
		/>
	</Field>
	<Field label={text.thickness}>
		{#if section === "box"}
			<div class="grid grid-cols-2 gap-1.5">
				<NumberField
					label={`${text.thickness} 1`}
					value={sides[0]}
					oncommit={(to) => oncommit({ thickness: [to, sides[1]] })}
				/>
				<NumberField
					label={`${text.thickness} 2`}
					value={sides[1]}
					oncommit={(to) => oncommit({ thickness: [sides[0], to] })}
				/>
			</div>
		{:else}
			<NumberField
				label={text.thickness}
				value={sides[0]}
				oncommit={(to) => oncommit({ thickness: to })}
			/>
		{/if}
	</Field>
</div>
