<script lang="ts">
	import Copy from "@lucide/svelte/icons/copy";
	import Trash from "@lucide/svelte/icons/trash-2";
	import Panel from "$lib/components/app/Panel.svelte";
	import ChoiceField from "$lib/components/fields/ChoiceField.svelte";
	import Field from "$lib/components/fields/Field.svelte";
	import TextField from "$lib/components/fields/TextField.svelte";
	import VectorField from "$lib/components/fields/VectorField.svelte";
	import { Button } from "$lib/components/ui/button";
	import { ADDABLE, copyOf } from "$lib/core/newShapes";
	import type { ShapeChanges } from "$lib/core/types";
	import { AXES, DIRECTIONS } from "$lib/core/types";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import LineFields from "./LineFields.svelte";
	import MirrorFields from "./MirrorFields.svelte";
	import RepeatFields from "./RepeatFields.svelte";

	const text = strings.settings;
	const shape = $derived(project.selected);
	const directionLabel = $derived(shape?.kind === "wedge" ? text.thin : text.tip);
	const copy = $derived(shape && copyOf(shape));
	// Lines and painted voxels have other fields than the rest, so they do not turn into them.
	const solids = ADDABLE.filter((kind) => kind !== "line");

	const same = <T extends string>(values: readonly T[]) =>
		values.map((value) => ({ value, label: value }));
	const named = <T extends string>(
		labels: Record<T, string>,
		values = Object.keys(labels) as T[],
	) => values.map((value) => ({ value, label: labels[value] }));

	async function edit(changes: ShapeChanges): Promise<boolean> {
		return shape !== null && project.apply({ op: "edit_shape", id: shape.id, ...changes });
	}
</script>

<Panel title={text.title} class="flex-1">
	{#if shape}
		<!-- Keyed, so that half-typed values do not move to the next shape. -->
		{#key shape.id}
			<div class="flex flex-col gap-3 px-1">
				<Field label={text.id}>
					<TextField
						label={text.id}
						value={shape.id}
						oncommit={(id) => project.rename(shape.id, id)}
					/>
				</Field>
				<div class="grid grid-cols-2 gap-2">
					<Field label={text.kind}>
						{#if shape.size}
							<ChoiceField
								label={text.kind}
								value={shape.kind}
								options={named(strings.kinds, solids)}
								onpick={(kind) => edit({ kind })}
							/>
						{:else}
							<span class="flex h-8 items-center text-sm">{strings.kinds[shape.kind]}</span>
						{/if}
					</Field>
					<Field label={text.mode}>
						<ChoiceField
							label={text.mode}
							value={shape.mode}
							options={named(strings.modes)}
							onpick={(mode) =>
								edit({
									mode,
									color: mode === "cut" ? undefined : (shape.color ?? project.activeColor?.name),
								})}
						/>
					</Field>
				</div>
				{#if shape.color}
					<Field label={text.color}>
						<ChoiceField
							label={text.color}
							value={shape.color}
							options={same(project.palette.map((color) => color.name))}
							onpick={(color) => edit({ color })}
						/>
					</Field>
				{/if}
				{#if shape.at}
					<Field label={text.at}>
						<VectorField label={text.at} value={shape.at} oncommit={(at) => edit({ at })} />
					</Field>
				{/if}
				{#if shape.size}
					<Field label={text.size}>
						<VectorField label={text.size} value={shape.size} oncommit={(size) => edit({ size })} />
					</Field>
				{/if}
				{#if shape.axis}
					<Field label={text.axis}>
						<ChoiceField
							label={text.axis}
							value={shape.axis}
							options={same(AXES)}
							onpick={(axis) => edit({ axis })}
						/>
					</Field>
				{/if}
				{#if shape.direction}
					<Field label={directionLabel}>
						<ChoiceField
							label={directionLabel}
							value={shape.direction}
							options={same(DIRECTIONS)}
							onpick={(direction) => edit({ direction })}
						/>
					</Field>
				{/if}
				{#if shape.flat}
					<Field label={text.flat}>
						<ChoiceField
							label={text.flat}
							value={shape.flat}
							options={same(DIRECTIONS)}
							onpick={(flat) => edit({ flat })}
						/>
					</Field>
				{/if}
				{#if shape.from && shape.to}
					<Field label={text.from}>
						<VectorField label={text.from} value={shape.from} oncommit={(from) => edit({ from })} />
					</Field>
					<Field label={text.to}>
						<VectorField label={text.to} value={shape.to} oncommit={(to) => edit({ to })} />
					</Field>
					<LineFields {shape} oncommit={edit} />
				{/if}
				{#if shape.cells}
					<Field label={text.cells}>
						<span class="text-sm">
							{text.cellCount(shape.cells_in_all ?? shape.cells.length)}
						</span>
					</Field>
				{/if}
				<Field label={text.mirror}>
					<MirrorFields {shape} oncommit={(mirror) => edit({ mirror })} />
				</Field>
				<RepeatFields repeat={shape.repeat} oncommit={(repeat) => edit({ repeat })} />
				<div class="mt-1 grid grid-cols-2 gap-2">
					<Button
						variant="outline"
						size="sm"
						disabled={!copy}
						onclick={() => copy && project.add(copy)}
					>
						<Copy />{text.duplicate}
					</Button>
					<Button
						variant="destructive"
						size="sm"
						title="Delete"
						onclick={() => project.apply({ op: "remove_shape", id: shape.id })}
					>
						<Trash />{text.remove}
					</Button>
				</div>
			</div>
		{/key}
	{:else}
		<p class="px-1 text-sm text-muted-foreground">{text.none}</p>
	{/if}
</Panel>
