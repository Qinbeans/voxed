<script lang="ts">
	import Plus from "@lucide/svelte/icons/plus";
	import X from "@lucide/svelte/icons/x";
	import Panel from "$lib/components/app/Panel.svelte";
	import VectorField from "$lib/components/fields/VectorField.svelte";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	const text = strings.points;
	let name = $state("");
	const points = $derived(project.project?.points ?? []);
	const part = $derived(project.activePart);
	const several = $derived(project.parts.length > 1);

	async function add(event: SubmitEvent) {
		event.preventDefault();
		// Setting a name that exists would move that point instead of adding one.
		const given = name.trim();
		if (!given || points.some((point) => point.name === given && point.part === part)) return;
		if (await project.apply({ op: "set_point", part, name: given, position: [0, 0, 0] })) name = "";
	}
</script>

<Panel title={text.title} class="max-h-[45%] shrink-0 border-t">
	<form class="mb-2 flex gap-1" onsubmit={add}>
		<Input
			class="h-8 px-2"
			placeholder={text.add}
			aria-label={text.add}
			autocomplete="off"
			bind:value={name}
		/>
		<Button type="submit" variant="ghost" size="icon-sm" aria-label={text.add}><Plus /></Button>
	</form>
	{#each points as point (`${point.part}/${point.name}`)}
		<div class="mb-2 flex flex-col gap-1 px-1">
			<div class="flex items-center justify-between text-sm">
				<span class="truncate">
					{point.name}
					{#if several}
						<span class="text-xs text-muted-foreground">{point.part}</span>
					{/if}
				</span>
				<Button
					variant="ghost"
					size="icon-xs"
					aria-label={`${text.remove} ${point.name}`}
					onclick={() => project.apply({ op: "remove_point", part: point.part, name: point.name })}
				>
					<X />
				</Button>
			</div>
			<VectorField
				label={point.name}
				value={point.position}
				step={0.5}
				oncommit={(position) =>
					project.apply({ op: "set_point", part: point.part, name: point.name, position })}
			/>
		</div>
	{:else}
		<p class="px-1 text-sm text-muted-foreground">{text.none}</p>
	{/each}
</Panel>
