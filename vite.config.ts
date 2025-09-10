import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import MonacoEditorPlugin from "vite-plugin-monaco-editor";
import path from "path";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
	plugins: [
		vue(),
		MonacoEditorPlugin({
			languageWorkers: ["json"], // 只加载需要的 worker，减少 bundle 体积
		}),
	],
	
	// 路径别名配置
	resolve: {
		alias: {
			"@": path.resolve(__dirname, "src"),
			"@/components": path.resolve(__dirname, "src/components"),
			"@/pages": path.resolve(__dirname, "src/pages"),
			"@/api": path.resolve(__dirname, "src/api"),
			"@/types": path.resolve(__dirname, "src/types"),
			"@/utils": path.resolve(__dirname, "src/utils"),
			"@/composables": path.resolve(__dirname, "src/composables"),
			"@/assets": path.resolve(__dirname, "src/assets"),
		},
	},
	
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
