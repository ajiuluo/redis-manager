import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import MonacoEditorPlugin from "vite-plugin-monaco-editor";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
	plugins: [
		vue(),
		MonacoEditorPlugin({
			languageWorkers: ["json"], // 只加载需要的 worker，减少 bundle 体积
		}),
	],
	optimizeDeps: {
		include: ["monaco-editor"],
	},

	worker: {
		format: "es", // Monaco 在 Vite 必须用 esmodule worker
	},

	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
		host: host || false,
		hmr: host
			? {
					protocol: "ws",
					host,
					port: 1421,
			  }
			: undefined,
		watch: {
			ignored: ["**/src-tauri/**"],
		},
		headers: {
			"Cross-Origin-Opener-Policy": "same-origin",
			// 不设置 Cross-Origin-Embedder-Policy
		},
	},
});
