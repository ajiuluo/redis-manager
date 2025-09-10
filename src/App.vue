<template>
	<n-config-provider
		:theme="darkTheme"
		:theme-overrides="darkThemeOverrides"
		:hljs="hljs">
		<n-global-style />
		<n-dialog-provider>
			<n-message-provider>
				<RedisDashboard />
			</n-message-provider>
		</n-dialog-provider>
	</n-config-provider>
</template>

<script setup>
	import RedisDashboard from "./pages/RedisDashboard.vue";
	// main.ts 或 App.vue 中
	import { darkTheme } from "naive-ui";
	import hljs from "highlight.js/lib/core";
	import json from "highlight.js/lib/languages/json"; // 改成 JSON 语言

	hljs.registerLanguage("json", json);

	const darkThemeOverrides = {
		Layout: {
			// 统一背景色
			color: "#1e1e1e",
			headerColor: "#1e1e1e",
			footerColor: "#1e1e1e",
			siderColor: "#1e1e1e",
		},
	};
</script>

<style>
	html,
	body,
	#app {
		height: 100%;
		margin: 0;
		padding: 0;
		overflow: hidden;
	}
</style>
