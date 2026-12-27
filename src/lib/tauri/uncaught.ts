import { isTauri } from "@tauri-apps/api/core";
import { error } from "@tauri-apps/plugin-log";
import { toast } from "svelte-sonner";
import { strings } from "$lib/strings/en";

/** Turns anything that can be thrown into a single log-friendly string. */
export function describeError(value: unknown): string {
	if (value instanceof Error) {
		// JavaScriptCore (WebKitGTK) stacks hold only frames, without "Name: message".
		const head = `${value.name}: ${value.message}`;
		return value.stack?.startsWith(head) ? value.stack : `${head}\n${value.stack ?? ""}`;
	}
	if (typeof value === "string") return value;
	try {
		return JSON.stringify(value) ?? String(value);
	} catch {
		return String(value);
	}
}

/** Identical log lines inside this window are dropped (e.g. an error in a render loop). */
const DEDUPE_MS = 1000;
const TOAST_ID = "unexpected-error";

/** Browsers fire this harmless error when layout settles late; nothing to report. */
const BENIGN_MESSAGE = /^ResizeObserver loop/;

function createReporter() {
	const lastSeen = new Map<string, number>();
	return (line: string) => {
		const now = Date.now();
		const previous = lastSeen.get(line);
		if (previous !== undefined && now - previous < DEDUPE_MS) return;
		lastSeen.set(line, now);
		// Keep the map from growing without bound.
		if (lastSeen.size > 50) {
			for (const [key, at] of lastSeen) if (now - at >= DEDUPE_MS) lastSeen.delete(key);
		}
		// Plain browsers (vite dev/preview) have no log plugin or IPC: keep the console, skip the toast.
		if (!isTauri()) {
			console.error(line);
			return;
		}
		error(line).catch(() => {});
		// A fixed id makes repeats update one toast instead of stacking.
		toast.error(strings.messages.unexpected, { id: TOAST_ID });
	};
}

/**
 * Logs uncaught errors and unhandled promise rejections through the Tauri log
 * plugin and shows a toast. Returns a function that removes the
 * handlers.
 */
export function installGlobalErrorHandlers(target: EventTarget = window): () => void {
	const report = createReporter();
	const onError = (event: Event) => {
		const e = event as ErrorEvent;
		if (e.error == null) {
			if (BENIGN_MESSAGE.test(e.message)) return;
			// No Error object (cross-origin or synthetic): fall back to the location.
			report(`Uncaught error: ${e.message} at ${e.filename}:${e.lineno}:${e.colno}`);
			return;
		}
		report(`Uncaught error: ${describeError(e.error)}`);
	};
	const onRejection = (event: Event) => {
		report(
			`Unhandled promise rejection: ${describeError((event as PromiseRejectionEvent).reason)}`,
		);
	};
	target.addEventListener("error", onError);
	target.addEventListener("unhandledrejection", onRejection);
	return () => {
		target.removeEventListener("error", onError);
		target.removeEventListener("unhandledrejection", onRejection);
	};
}
