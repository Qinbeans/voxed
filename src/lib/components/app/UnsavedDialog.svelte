<script lang="ts">
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import { Button } from "$lib/components/ui/button";
	import { project } from "$lib/stores/project.svelte";
	import { strings } from "$lib/strings/en";

	const text = strings.unsaved;
</script>

<AlertDialog.Root
	bind:open={() => project.asking, (open) => !open && project.answerUnsaved("cancel")}
>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>{text.title}</AlertDialog.Title>
			<AlertDialog.Description>
				{text.description(project.project?.name ?? "")}
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<Button variant="outline" onclick={() => project.answerUnsaved("cancel")}>
				{text.cancel}
			</Button>
			<Button variant="destructive" onclick={() => project.answerUnsaved("discard")}>
				{text.discard}
			</Button>
			<Button onclick={() => project.answerUnsaved("save")}>{text.save}</Button>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
