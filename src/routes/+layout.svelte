<script lang="ts">
	import { onDestroy } from "svelte";
	import "../app.css";
	import { Toaster } from "$lib/components/ui/sonner";
	import { forwardCspViolations } from "$lib/tauri/csp";
	import { installGlobalErrorHandlers } from "$lib/tauri/uncaught";

	let { children } = $props();

	// Both reach the app's log file in every build, not only the developer tools.
	onDestroy(forwardCspViolations());
	onDestroy(installGlobalErrorHandlers());
</script>

<Toaster position="top-center" />
{@render children()}
