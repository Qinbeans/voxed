import { toast } from "svelte-sonner";
import { messageOf } from "$lib/core/errors";
import * as ipc from "$lib/core/ipc";
import type { AgentStatus } from "$lib/core/types";

/** Whether agents can connect to this window, and how. */
export class AgentsStore {
	status = $state.raw<AgentStatus | null>(null);

	readonly on = $derived(this.status?.url != null);

	load(): Promise<boolean> {
		return this.#ask(ipc.agentStatus);
	}

	switch(on: boolean): Promise<boolean> {
		return this.#ask(() => ipc.switchAgents(on));
	}

	renewToken(): Promise<boolean> {
		return this.#ask(ipc.renewAgentToken);
	}

	/** Resolves to whether it worked; a person is told if not. */
	async #ask(work: () => Promise<AgentStatus>): Promise<boolean> {
		try {
			this.status = await work();
			return true;
		} catch (error) {
			toast.error(messageOf(error));
			return false;
		}
	}
}

export const agents = new AgentsStore();
