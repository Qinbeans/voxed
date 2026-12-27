/** Ready-made settings for the programs agents run in. */

/** Not "voxed", which may already be the server without a window. */
const NAME = "voxed-window";

export interface Address {
	url: string;
	token: string;
}

/** To run in a terminal. Neither the address nor the token has characters a shell minds. */
export function claudeCommand({ url, token }: Address): string {
	return `claude mcp add --transport http ${NAME} ${url} --header "Authorization: Bearer ${token}"`;
}

/** For the many programs that take a file like this. */
export function mcpJson({ url, token }: Address): string {
	const server = { type: "http", url, headers: { Authorization: `Bearer ${token}` } };
	return JSON.stringify({ mcpServers: { [NAME]: server } }, null, 2);
}
