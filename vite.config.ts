/// <reference types="vitest/config" />

import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vite";

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(), svelteTesting()],

	// So that Rust's errors stay on screen.
	clearScreen: false,
	server: {
		// Fixed, because src-tauri/tauri.conf.json names it.
		port: 1430,
		strictPort: true,
		host: "127.0.0.1",
		watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"] },
	},

	test: {
		environment: "jsdom",
		include: ["src/**/*.test.ts"],
		setupFiles: ["./src/vitest-setup.ts"],
	},
});
