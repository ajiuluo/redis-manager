<template>
  <n-modal
    v-model:show="visible"
    :mask-closable="false"
    preset="card"
    class="settings-modal"
    :style="{ width: '800px', minHeight: '520px', maxHeight: '85vh' }"
    :title="$t('settings.title')"
    :bordered="false"
    size="huge"
    role="dialog"
    aria-modal="true"
  >
    <template #header>
      <div class="settings-header">
        <n-icon size="20" class="header-icon">
          <Settings20Regular />
        </n-icon>
        <span>{{ $t('settings.title') }}</span>
      </div>
    </template>

    <div class="settings-content">
      <!-- 左侧导航 -->
      <div class="settings-nav">
        <n-menu
          v-model:value="activeTab"
          :options="menuOptions"
          mode="vertical"
          :root-indent="24"
          @update:value="handleTabChange"
        />
      </div>

      <!-- 右侧内容 -->
      <div class="settings-main">
        <n-scrollbar style="flex: 1; overflow-y: auto;">
          <div class="settings-panel">
            <!-- 常规设置 -->
            <div v-show="activeTab === 'general'" class="panel-content">
              <h3>{{ $t('settings.general') }}</h3>
              
              <n-form :model="localSettings" label-placement="left" label-width="120px">
                <n-form-item :label="$t('settings.language')">
                  <n-select
                    v-model:value="localSettings.language"
                    :options="languageOptions"
                    style="width: 200px"
                    @update:value="handleLanguageChange"
                  />
                </n-form-item>

                <n-form-item :label="$t('settings.autoSave')">
                  <n-switch v-model:value="localSettings.autoSave" />
                </n-form-item>

                <n-form-item :label="$t('settings.confirmDelete')">
                  <n-switch v-model:value="localSettings.confirmDelete" />
                </n-form-item>

                <n-form-item :label="$t('settings.maxConnections')">
                  <n-input-number
                    v-model:value="localSettings.maxConnections"
                    :min="1"
                    :max="50"
                    style="width: 120px"
                  />
                </n-form-item>

                <n-form-item :label="$t('settings.connectionTimeout')">
                  <n-input-number
                    v-model:value="localSettings.connectionTimeout"
                    :min="1000"
                    :max="60000"
                    :step="1000"
                    style="width: 120px"
                  >
                    <template #suffix>ms</template>
                  </n-input-number>
                </n-form-item>
              </n-form>
            </div>

            <!-- 外观设置 -->
            <div v-show="activeTab === 'appearance'" class="panel-content">
              <h3>{{ $t('settings.appearance') }}</h3>
              
              <n-form :model="localSettings.theme" label-placement="left" label-width="120px">
                <n-form-item :label="$t('settings.theme')">
                  <n-radio-group v-model:value="localSettings.theme.mode">
                    <n-radio-button value="light">
                      {{ $t('settings.themeLight') }}
                    </n-radio-button>
                    <n-radio-button value="dark">
                      {{ $t('settings.themeDark') }}
                    </n-radio-button>
                  </n-radio-group>
                </n-form-item>

                <n-form-item :label="$t('settings.primaryColor')">
                  <n-color-picker
                    v-model:value="localSettings.theme.primaryColor"
                    :show-alpha="false"
                    style="width: 80px"
                  />
                </n-form-item>

                <n-form-item :label="$t('settings.fontSize')">
                  <n-slider
                    v-model:value="localSettings.theme.fontSize"
                    :min="12"
                    :max="20"
                    :step="1"
                    :marks="fontSizeMarks"
                    style="width: 200px"
                  />
                </n-form-item>

                <n-form-item :label="$t('settings.borderRadius')">
                  <n-slider
                    v-model:value="localSettings.theme.borderRadius"
                    :min="0"
                    :max="12"
                    :step="1"
                    :marks="borderRadiusMarks"
                    style="width: 200px"
                  />
                </n-form-item>
              </n-form>
            </div>

            <!-- 编辑器设置 -->
            <div v-show="activeTab === 'editor'" class="panel-content">
              <h3>{{ $t('settings.editor') }}</h3>
              
              <n-form :model="localUserPreferences" label-placement="left" label-width="120px">
                <n-form-item :label="$t('settings.editorTheme')">
                  <n-radio-group v-model:value="localUserPreferences.editorTheme">
                    <n-radio-button value="light">
                      {{ $t('settings.themeLight') }}
                    </n-radio-button>
                    <n-radio-button value="dark">
                      {{ $t('settings.themeDark') }}
                    </n-radio-button>
                  </n-radio-group>
                </n-form-item>

                <n-form-item :label="$t('settings.showLineNumbers')">
                  <n-switch v-model:value="localUserPreferences.showLineNumbers" />
                </n-form-item>

                <n-form-item :label="$t('settings.wordWrap')">
                  <n-switch v-model:value="localUserPreferences.wordWrap" />
                </n-form-item>

                <n-form-item :label="$t('settings.autoFormat')">
                  <n-switch v-model:value="localUserPreferences.autoFormat" />
                </n-form-item>

                <n-form-item :label="$t('settings.fontSize')">
                  <n-slider
                    v-model:value="localUserPreferences.fontSize"
                    :min="10"
                    :max="24"
                    :step="1"
                    :marks="editorFontSizeMarks"
                    style="width: 200px"
                  />
                </n-form-item>
              </n-form>
            </div>

            <!-- 高级设置 -->
            <div v-show="activeTab === 'advanced'" class="panel-content">
              <h3>{{ $t('settings.advanced') }}</h3>
              
              <n-space vertical size="large">
                <n-card :title="$t('settings.importExportSettings')" size="small">
                  <n-space>
                    <n-button @click="handleExportSettings">
                      <template #icon>
                        <n-icon><ArrowDownload20Regular /></n-icon>
                      </template>
                      {{ $t('settings.exportSettings') }}
                    </n-button>
                    <n-button @click="handleImportSettings">
                      <template #icon>
                        <n-icon><ArrowUpload20Regular /></n-icon>
                      </template>
                      {{ $t('settings.importSettings') }}
                    </n-button>
                  </n-space>
                </n-card>

                <n-card :title="$t('settings.resetSettings')" size="small">
                  <n-space vertical>
                    <p>{{ $t('settings.resetWarning') }}</p>
                    <n-button
                      type="warning"
                      @click="handleResetSettings"
                    >
                      <template #icon>
                        <n-icon><ArrowReset20Regular /></n-icon>
                      </template>
                      {{ $t('settings.resetSettings') }}
                    </n-button>
                  </n-space>
                </n-card>
              </n-space>
            </div>
          </div>
        </n-scrollbar>
      </div>
    </div>

    <template #footer>
      <div class="settings-footer">
        <n-space justify="end">
          <n-button @click="handleClose">
            {{ $t('common.cancel') }}
          </n-button>
          <n-button type="primary" @click="handleSave">
            {{ $t('common.save') }}
          </n-button>
        </n-space>
      </div>
    </template>

    <!-- 隐藏的文件输入 -->
    <input
      ref="fileInputRef"
      type="file"
      accept=".json"
      style="display: none"
      @change="handleFileImport"
    />
  </n-modal>
</template>

<script setup lang="ts">
import { ref, computed, watch, h } from 'vue'
import { useMessage, useDialog } from 'naive-ui'
import { useI18n } from 'vue-i18n'
import {
  Settings20Regular,
  ArrowDownload20Regular,
  ArrowUpload20Regular,
  ArrowReset20Regular,
  DarkTheme20Regular,
  Code20Regular,
  Settings20Filled
} from '@vicons/fluent'
import { useSettingsStore } from '../stores/settings'
import { supportedLocales } from '../locales'

// 组合式函数
const { t, locale } = useI18n()
const message = useMessage()
const dialog = useDialog()
const settingsStore = useSettingsStore()

// 组件属性
interface Props {
  visible: boolean
}

interface Emits {
  (e: 'update:visible', value: boolean): void
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

// 响应式数据
const activeTab = ref('general')
const fileInputRef = ref<HTMLInputElement>()
const localSettings = ref({ ...settingsStore.settings })
const localUserPreferences = ref({ ...settingsStore.userPreferences })

// 计算属性
const visible = computed({
  get: () => props.visible,
  set: (value) => emit('update:visible', value)
})

const languageOptions = computed(() => 
  supportedLocales.map(locale => ({
    label: `${locale.flag} ${locale.name}`,
    value: locale.key,
  }))
)

const menuOptions = computed(() => [
  {
    label: t('settings.general'),
    key: 'general',
    icon: () => h(Settings20Filled),
  },
  {
    label: t('settings.appearance'),
    key: 'appearance',
    icon: () => h(DarkTheme20Regular),
  },
  {
    label: t('settings.editor'),
    key: 'editor',
    icon: () => h(Code20Regular),
  },
  {
    label: t('settings.advanced'),
    key: 'advanced',
    icon: () => h(Settings20Regular),
  },
])

const fontSizeMarks = computed(() => ({
  12: '12px',
  14: '14px',
  16: '16px',
  18: '18px',
  20: '20px',
}))

const borderRadiusMarks = computed(() => ({
  0: '0px',
  3: '3px',
  6: '6px',
  9: '9px',
  12: '12px',
}))

const editorFontSizeMarks = computed(() => ({
  10: '10px',
  12: '12px',
  14: '14px',
  16: '16px',
  18: '18px',
  20: '20px',
  22: '22px',
  24: '24px',
}))

// 监听设置变化
watch(() => props.visible, (newVisible) => {
  if (newVisible) {
    // 重置本地设置为当前存储的设置
    localSettings.value = { ...settingsStore.settings }
    localUserPreferences.value = { ...settingsStore.userPreferences }
  }
})

// 方法
const handleTabChange = (value: string) => {
  activeTab.value = value
}

const handleLanguageChange = (value: string) => {
  localSettings.value.language = value
  locale.value = value
}

const handleClose = () => {
  visible.value = false
}

const handleSave = () => {
  try {
    settingsStore.updateSettings(localSettings.value)
    settingsStore.updateUserPreferences(localUserPreferences.value)
    message.success(t('settings.settingsSaved'))
    visible.value = false
  } catch (error) {
    message.error(t('errors.saveError'))
    console.error('Failed to save settings:', error)
  }
}

const handleExportSettings = () => {
  try {
    const exportData = settingsStore.exportSettings()
    const dataStr = JSON.stringify(exportData, null, 2)
    const dataBlob = new Blob([dataStr], { type: 'application/json' })
    
    const link = document.createElement('a')
    link.href = URL.createObjectURL(dataBlob)
    link.download = `redis-manager-settings-${new Date().toISOString().split('T')[0]}.json`
    link.click()
    
    URL.revokeObjectURL(link.href)
    message.success(t('settings.exportSuccess'))
  } catch (error) {
    message.error(t('settings.exportFailed'))
    console.error('Export settings error:', error)
  }
}

const handleImportSettings = () => {
  fileInputRef.value?.click()
}

const handleFileImport = (event: Event) => {
  const file = (event.target as HTMLInputElement).files?.[0]
  if (!file) return

  const reader = new FileReader()
  reader.onload = (e) => {
    try {
      const data = JSON.parse(e.target?.result as string)
      if (settingsStore.importSettings(data)) {
        localSettings.value = { ...settingsStore.settings }
        localUserPreferences.value = { ...settingsStore.userPreferences }
        message.success(t('settings.importSuccess'))
      } else {
        message.error(t('settings.importFailed'))
      }
    } catch (error) {
      message.error(t('settings.importFormatError'))
      console.error('Import settings error:', error)
    }
  }
  reader.readAsText(file)
}

const handleResetSettings = () => {
  dialog.warning({
    title: t('settings.confirmReset'),
    content: t('settings.resetWarningDetail'),
    positiveText: t('common.confirm'),
    negativeText: t('common.cancel'),
    onPositiveClick: () => {
      settingsStore.resetSettings()
      localSettings.value = { ...settingsStore.settings }
      localUserPreferences.value = { ...settingsStore.userPreferences }
      message.success(t('settings.settingsReset'))
    }
  })
}
</script>

<style scoped>
.settings-modal {
  --border-radius: 8px;
}

.settings-modal :deep(.n-card) {
  height: 100%;
  display: flex;
  flex-direction: column;
  min-height: 520px;
}

.settings-modal :deep(.n-card__content) {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  padding-bottom: 0;
}

.settings-modal :deep(.n-card__footer) {
  flex-shrink: 0;
  margin-top: auto;
}

.settings-header {
  display: flex;
  align-items: center;
  gap: 8px;
}

.header-icon {
  color: var(--n-primary-color);
}

.settings-content {
  display: flex;
  gap: 24px;
  height: 360px;
}

.settings-nav {
  width: 200px;
  border-right: 1px solid var(--n-border-color);
  padding-right: 16px;
  flex-shrink: 0;
}

.settings-main {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.panel-content {
  padding: 16px;
}

.panel-content h3 {
  margin: 0 0 24px 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--n-text-color-1);
}

.settings-footer {
  border-top: 1px solid var(--n-border-color);
  padding: 20px 0;
  margin-top: 16px;
  flex-shrink: 0;
}

:deep(.n-form-item) {
  margin-bottom: 24px;
}

:deep(.n-card) {
  border-radius: var(--border-radius);
}

:deep(.n-menu-item-content) {
  border-radius: 6px;
}
</style>