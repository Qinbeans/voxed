/** What to say about a change by an agent, and what to point at. */

import { strings } from "$lib/strings/en";
import type { AgentChange } from "./types";

const text = strings.agents;

function some(ids: string[]): string {
	return ids.length > 1 ? text.more(ids[0], ids.length - 1) : ids[0];
}

/** The shapes to point at in the new model. */
export function touched({ difference }: AgentChange): string[] {
	const renamed = difference.renamed.map(([, now]) => now);
	return [...difference.added, ...difference.changed, ...renamed];
}

/** Such as "Agent added barrel and 2 more". Null when there is nothing to see. */
export function describe({ tool, difference, opened }: AgentChange): string | null {
	if (opened) return text.did(text.opened);
	if (tool === "save_project") return text.did(text.saved);
	const { added, changed, removed, renamed, reordered, palette, points, parts, clips } = difference;
	const told = [
		added.length > 0 && text.added(some(added)),
		changed.length > 0 && text.changed(some(changed)),
		removed.length > 0 && text.removed(some(removed)),
		renamed.length > 0 && text.renamed(...renamed[0]),
		reordered && text.reordered,
		palette && text.palette,
		points && text.points,
		parts && text.parts,
		clips.length > 0 && text.clips(some(clips)),
	].filter((part) => part !== false);
	if (told.length === 0) return null;
	const what = told.join(", ");
	if (tool === "undo") return text.did(`${text.undid}: ${what}`);
	if (tool === "redo") return text.did(`${text.redid}: ${what}`);
	return text.did(what);
}
