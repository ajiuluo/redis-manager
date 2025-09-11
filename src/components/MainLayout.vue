<template>
  <n-layout class="main-layout">
    <!-- 头部工具栏 -->
    <n-layout-header class="layout-header">
      <n-space size="small" class="header-actions">
        <n-button
          v-for="btn in headerButtons"
          :key="btn.key"
          :type="btn.type"
          :loading="globalLoading"
          :disabled="btn.disabled"
          @click="btn.onClick"
          :title="btn.tooltip"
        >
          <template #icon>
            <n-icon size="20px">
              <component :is="btn.icon" />
            </n-icon>
          </template>
          {{ btn.label }}
        </n-button>
      </n-space>
    </n-layout-header>

    <!-- 主体内容区 -->
    <n-layout has-sider class="content-layout">
      <n-split
        direction="horizontal"
        :default-size="0.3"
        :max="0.75"
        :min="0.2"
        :resize-trigger-size="2"
      >
        <!-- 左侧边栏 -->
        <template #1>
          <n-layout-sider
            class="layout-sider"
            :width="'100%'"
            collapse-mode="width"
            content-style="padding: 8px; height: 100%; overflow: auto;"
          >
            <slot name="sidebar" />
          </n-layout-sider>
        </template>

        <!-- 右侧主内容区 -->
        <template #2>
          <n-layout-content class="main-content">
            <div class="content-wrapper">
              <slot name="content" />
            </div>
          </n-layout-content>
        </template>
      </n-split>
    </n-layout>

    <!-- 全局加载遮罩 -->
    <n-spin
      v-if="globalLoading"
      class="global-loading"
      :show="true"
      size="large"
    >
      <div class="loading-content">
        <p>{{ loadingText }}</p>
      </div>
    </n-spin>
  </n-layout>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Component } from 'vue'

export interface HeaderButton {
  key: string
  label: string
  icon: Component
  type: 'default' | 'primary' | 'info' | 'success' | 'warning' | 'error'
  onClick: () => void
  disabled?: boolean
  tooltip?: string
}

interface Props {
  headerButtons?: HeaderButton[]
  globalLoading?: boolean
  loadingText?: string
}

withDefaults(defineProps<Props>(), {
  headerButtons: () => [],
  globalLoading: false,
  loadingText: () => useI18n().t('common.loading')
})
</script>

<style scoped>
.main-layout {
  height: 100vh;
  width: 100vw;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.layout-header {
  z-index: 10;
  height: 8vh;
  border-bottom: 1px solid var(--n-border-color);
  background-color: var(--n-card-color);
}

.header-actions {
  display: flex;
  justify-content: flex-start;
  align-items: center;
  height: 100%;
  padding: 0 16px;
}

.content-layout {
  height: 92vh;
  overflow: hidden;
}

.layout-sider {
  height: 100%;
  border-right: 1px solid var(--n-border-color);
  background-color: var(--n-card-color);
}

.main-content {
  height: 100%;
  overflow: hidden;
  background-color: var(--n-body-color);
}

.content-wrapper {
  height: 100%;
  padding: 16px;
  overflow: auto;
}

.global-loading {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 9999;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(0, 0, 0, 0.6);
  backdrop-filter: blur(4px);
}

.loading-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  color: white;
}

.loading-content p {
  margin: 0;
  font-size: 16px;
  font-weight: 500;
}

/* 滚动条样式优化 */
.content-wrapper::-webkit-scrollbar {
  width: 6px;
}

.content-wrapper::-webkit-scrollbar-track {
  background: transparent;
}

.content-wrapper::-webkit-scrollbar-thumb {
  background-color: var(--n-scrollbar-color);
  border-radius: 3px;
}

.content-wrapper::-webkit-scrollbar-thumb:hover {
  background-color: var(--n-scrollbar-color-hover);
}

/* 分割线样式 */
:deep(.n-split-pane__trigger) {
  background-color: var(--n-border-color);
  transition: background-color 0.3s ease;
}

:deep(.n-split-pane__trigger:hover) {
  background-color: var(--n-primary-color);
}

/* 响应式适配 */
@media (max-width: 768px) {
  .header-actions {
    padding: 0 8px;
  }
  
  .content-wrapper {
    padding: 8px;
  }
}
</style>