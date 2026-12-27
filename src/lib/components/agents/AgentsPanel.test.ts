import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import type { AgentStatus } from "$lib/core/types";
import { agents } from "$lib/stores/agents.svelte";
import AgentsPanel from "./AgentsPanel.svelte";

const url = "http://127.0.0.1:47615/mcp";
let status: AgentStatus;

beforeEach(async () => {
	status = { url: null, token: "abc123", usual: true };
	mockIPC((command, args) => {
		if (command === "switch_agents") status.url = (args as { on: boolean }).on ? url : null;
		if (command === "renew_agent_token") status.token = "def456";
		return { ...status };
	});
	await agents.load();
});

it("is off at first, and shows the address but not the token when switched on", async () => {
	const user = userEvent.setup();
	const { container } = render(AgentsPanel);
	expect(screen.queryByText(url)).toBeNull();
	await user.click(screen.getByRole("switch"));
	expect(await screen.findByText(url)).toBeVisible();
	expect(container.innerHTML).not.toContain("abc123");
	await user.click(screen.getByLabelText("Show the token"));
	expect(screen.getByText("abc123")).toBeVisible();
});

it("copies settings that work, with the newest token", async () => {
	const user = userEvent.setup();
	await agents.switch(true);
	render(AgentsPanel);
	await user.click(screen.getByText("New token"));
	await user.click(screen.getByText("Copy as JSON"));
	const { mcpServers } = JSON.parse(await navigator.clipboard.readText());
	const headers = { Authorization: "Bearer def456" };
	expect(mcpServers["voxed-window"]).toEqual({ type: "http", url, headers });
	await user.click(screen.getByText("Copy the Claude Code command"));
	expect(await navigator.clipboard.readText()).toBe(
		`claude mcp add --transport http voxed-window ${url} --header "Authorization: Bearer def456"`,
	);
});
