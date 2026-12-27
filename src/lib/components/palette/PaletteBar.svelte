<script lang="ts">
	import Pencil from "@lucide/svelte/icons/pencil";
	import Plus from "@lucide/svelte/icons/plus";
	import { Button, buttonVariants } from "$lib/components/ui/button";
	import * as Popover from "$lib/components/ui/popover";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import ColorForm from "./ColorForm.svelte";

	const text = strings.palette;
	const active = $derived(project.activeColor);

	let swatches: HTMLDivElement;
	// A new or renamed colour may be further down.
	$effect(() => {
		if (active) swatches.querySelector("[aria-pressed=true]")?.scrollIntoView({ block: "nearest" });
	});

	/** New shapes get this colour, and so does the selected one. */
	function use(name: string) {
		project.color = name;
		const shape = project.selected;
		if (shape && shape.mode !== "cut" && shape.color !== name)
			void project.apply({ op: "edit_shape", id: shape.id, color: name });
	}

	async function add() {
		const taken = new Set(project.palette.map(({ name }) => name));
		let number = project.palette.length + 1;
		while (taken.has(`color-${number}`)) number++;
		const name = `color-${number}`;
		const colors = [{ name, color: active?.color ?? "#808080" }];
		if (await project.apply({ op: "set_palette", colors })) project.color = name;
	}
</script>

<section class="flex shrink-0 items-start gap-2 border-t p-2" aria-label={text.title}>
	<div bind:this={swatches} class="flex max-h-30 flex-1 flex-wrap gap-1.5 overflow-y-auto p-0.5">
		{#each project.palette as color (color.name)}
			<button
				type="button"
				class={[
					"flex h-8 items-center gap-1.5 rounded-md border px-2 text-xs outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring",
					color.name === active?.name && "border-primary bg-muted",
				]}
				aria-label={text.use(color.name)}
				aria-pressed={color.name === active?.name}
				onclick={() => use(color.name)}
			>
				<span class="size-4 rounded-sm" style:background-color={color.color}></span>
				{color.name}
			</button>
		{/each}
	</div>
	<Popover.Root>
		<Popover.Trigger
			class={buttonVariants({ variant: "ghost", size: "icon-sm" })}
			aria-label={text.edit}
			title={text.edit}
			disabled={!active}
		>
			<Pencil />
		</Popover.Trigger>
		<Popover.Content align="end" side="top" class="w-60 gap-3">
			{#if active}
				<ColorForm color={active} />
			{/if}
		</Popover.Content>
	</Popover.Root>
	<Button variant="ghost" size="icon-sm" aria-label={text.add} title={text.add} onclick={add}>
		<Plus />
	</Button>
</section>
