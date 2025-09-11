<template>
	<n-config-provider
		:theme="currentTheme"
		:theme-overrides="themeOverrides"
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
	import { computed, watch } from 'vue'
	import RedisDashboard from "./pages/RedisDashboard.vue";
	import { darkTheme, lightTheme } from "naive-ui";
	import { useSettingsStore } from './stores/settings'
	import { setLocale } from './plugins/i18n'
	import hljs from "highlight.js/lib/core";
	import json from "highlight.js/lib/languages/json";

	hljs.registerLanguage("json", json);

	// 使用设置存储
	const settingsStore = useSettingsStore()

	// 计算当前主题
	const currentTheme = computed(() => {
		return settingsStore.isDarkMode ? darkTheme : lightTheme
	})

	// 主题覆盖
	const themeOverrides = computed(() => {
		const { primaryColor, borderRadius, fontSize } = settingsStore.currentTheme
		
		return {
			Layout: {
				// 统一背景色
				color: settingsStore.isDarkMode ? "#1e1e1e" : "#ffffff",
				headerColor: settingsStore.isDarkMode ? "#1e1e1e" : "#ffffff",
				footerColor: settingsStore.isDarkMode ? "#1e1e1e" : "#ffffff",
				siderColor: settingsStore.isDarkMode ? "#1e1e1e" : "#ffffff",
			},
			common: {
				primaryColor,
				borderRadius: `${borderRadius}px`,
				fontSize: `${fontSize}px`,
			},
		}
	})

	// 监听语言变化
	watch(
		() => settingsStore.currentLanguage,
		(newLanguage) => {
			setLocale(newLanguage)
		},
		{ immediate: true }
	)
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
