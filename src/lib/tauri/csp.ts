import { error } from "@tauri-apps/plugin-log";

/** Formats a CSP violation as a single log line. */
export function describeViolation(e: SecurityPolicyViolationEvent): string {
	const where = e.sourceFile ? ` at ${e.sourceFile}:${e.lineNumber}:${e.columnNumber}` : "";
	return `CSP violation: ${e.effectiveDirective || e.violatedDirective} blocked ${e.blockedURI || "(inline)"}${where}`;
}

/**
 * Forwards every `securitypolicyviolation` event to the Tauri log plugin, so
 * CSP problems show up on stdout and in the app log file in every build, not
 * only in the WebView devtools. Returns a function that removes the listener.
 */
export function forwardCspViolations(target: EventTarget = document): () => void {
	const listener = (event: Event) => {
		error(describeViolation(event as SecurityPolicyViolationEvent)).catch(() => {});
	};
	target.addEventListener("securitypolicyviolation", listener);
	return () => target.removeEventListener("securitypolicyviolation", listener);
}
