import { z } from "./zod";

const CommandErrorSchema = z.object({ code: z.string(), message: z.string() });

/** What to tell a person about anything that was thrown. */
export function messageOf(error: unknown): string {
	const known = CommandErrorSchema.safeParse(error);
	if (known.success) return known.data.message;
	return error instanceof Error ? error.message : String(error);
}
