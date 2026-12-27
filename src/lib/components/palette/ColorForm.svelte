<script lang="ts">
	import Field from "$lib/components/fields/Field.svelte";
	import TextField from "$lib/components/fields/TextField.svelte";
	import { Button } from "$lib/components/ui/button";
	import type { PaletteColor } from "$lib/core/types";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	let { color }: { color: PaletteColor } = $props();
	const text = strings.palette;

	const recolor = (hex: string) =>
		project.apply({ op: "edit_color", name: color.name, color: hex });

	async function rename(name: string) {
		if (await project.apply({ op: "edit_color", name: color.name, new_name: name }))
			project.color = name;
	}

	function remove() {
		const rest = project.palette.filter(({ name }) => name !== color.name);
		return project.apply({
			op: "set_palette",
			// Otherwise colours left out would stay.
			replace: true,
			colors: rest.map(({ name, color }) => ({ name, color })),
		});
	}
</script>

<Field label={text.name}>
	<TextField label={text.name} value={color.name} oncommit={rename} />
</Field>
<Field label={text.hex}>
	<div class="flex gap-2">
		<input
			type="color"
			class="h-8 w-12 shrink-0 rounded-md border bg-transparent"
			aria-label={text.edit}
			value={color.color}
			onchange={(event) => recolor(event.currentTarget.value)}
		>
		<TextField label={text.hex} value={color.color} oncommit={recolor} />
	</div>
</Field>
<Button variant="destructive" size="sm" onclick={remove}>{text.remove}</Button>
