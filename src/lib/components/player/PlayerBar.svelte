<script lang="ts">
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import Repeat from "@lucide/svelte/icons/repeat";
	import StepBack from "@lucide/svelte/icons/step-back";
	import StepForward from "@lucide/svelte/icons/step-forward";
	import ChoiceField from "$lib/components/fields/ChoiceField.svelte";
	import { Button } from "$lib/components/ui/button";
	import type { Speed } from "$lib/stores/player.svelte";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";
	import TimeBar from "./TimeBar.svelte";

	const text = strings.player;
	const player = project.player;
	const SPEEDS = (["1", "0.5", "0.25"] as const).map((value) => ({
		value,
		label: text.speeds[value],
	}));

	const poses = $derived(Object.keys(project.project?.poses ?? {}));
	const clips = $derived(project.project?.clips ?? []);
	// Names hold no colon.
	const options = $derived([
		{ value: "", label: text.modelled },
		...poses.map((name) => ({ value: `pose:${name}`, label: text.pose(name) })),
		...clips.map(({ name }) => ({ value: `clip:${name}`, label: text.clip(name) })),
	]);
	const value = $derived(player.watched ? `${player.watched.kind}:${player.watched.name}` : "");
	const clip = $derived(
		player.watched?.kind === "clip"
			? clips.find(({ name }) => name === player.watched?.name)
			: undefined,
	);

	function pick(value: string) {
		const [kind, name] = value.split(":");
		void project.watch(kind === "pose" || kind === "clip" ? { kind, name } : null);
	}

	$effect(() => {
		if (!player.playing) return;
		let before = performance.now();
		let next = requestAnimationFrame(function tick(now) {
			player.advance(now - before);
			before = now;
			next = requestAnimationFrame(tick);
		});
		return () => cancelAnimationFrame(next);
	});
</script>

{#if options.length > 1}
	<section class="flex shrink-0 flex-col gap-2 border-t p-2" aria-label={text.title}>
		<div class="flex items-center gap-2">
			<div class="w-44 shrink-0">
				<ChoiceField label={text.show} {value} {options} onpick={pick} />
			</div>
			{#if clip}
				<div class="flex shrink-0 items-center">
					<Button
						variant="ghost"
						size="icon-sm"
						title={text.back}
						aria-label={text.back}
						disabled={player.step === 0}
						onclick={() => player.seek(player.step - 1)}
					>
						<StepBack />
					</Button>
					<Button
						variant="secondary"
						size="icon-sm"
						title={player.playing ? text.pause : text.play}
						aria-label={player.playing ? text.pause : text.play}
						onclick={() => player.toggle()}
					>
						{#if player.playing}
							<Pause />
						{:else}
							<Play />
						{/if}
					</Button>
					<Button
						variant="ghost"
						size="icon-sm"
						title={text.forward}
						aria-label={text.forward}
						disabled={player.step === player.last}
						onclick={() => player.seek(player.step + 1)}
					>
						<StepForward />
					</Button>
				</div>
				<span class="flex-1 text-xs text-muted-foreground tabular-nums"
					>{text.at(player.frame?.at ?? 0, clip.duration)}</span
				>
				<Button
					variant={player.loop ? "secondary" : "ghost"}
					size="icon-sm"
					title={text.loop}
					aria-label={text.loop}
					aria-pressed={player.loop}
					onclick={() => {
						player.loop = !player.loop;
					}}
				>
					<Repeat />
				</Button>
				<div class="w-32 shrink-0">
					<ChoiceField
						label={text.speed}
						value={player.speed}
						options={SPEEDS}
						onpick={(speed: Speed) => {
							player.speed = speed;
						}}
					/>
				</div>
			{:else if player.watched}
				<p class="truncate text-xs text-muted-foreground">{text.about}</p>
			{/if}
		</div>
		{#if clip}
			<TimeBar {clip} />
		{/if}
	</section>
{/if}
