import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { AppSettings, ThemeConfig, UserPreferences } from '../types/common'

export const useSettingsStore = defineStore('settings', () => {
  // 默认设置
  const defaultSettings: AppSettings = {
    theme: {
      mode: 'dark',
      primaryColor: '#1890ff',
      borderRadius: 6,
      fontSize: 14,
    },
    language: 'zh-CN',
    autoSave: true,
    confirmDelete: true,
    maxConnections: 10,
    connectionTimeout: 5000,
  }

  const defaultUserPreferences: UserPreferences = {
    editorTheme: 'dark',
    fontSize: 14,
    wordWrap: true,
    showLineNumbers: true,
    autoFormat: true,
    confirmActions: true,
  }

  // 响应式状态
  const settings = ref<AppSettings>({ ...defaultSettings })
  const userPreferences = ref<UserPreferences>({ ...defaultUserPreferences })
  const isSettingsDialogVisible = ref(false)

  // 计算属性
  const currentLanguage = computed(() => settings.value.language)
  const currentTheme = computed(() => settings.value.theme)
  const isDarkMode = computed(() => settings.value.theme.mode === 'dark')

  // 本地存储键名
  const SETTINGS_STORAGE_KEY = 'redis-manager-settings'
  const PREFERENCES_STORAGE_KEY = 'redis-manager-preferences'

  // 加载设置
  const loadSettings = () => {
    try {
      const stored = localStorage.getItem(SETTINGS_STORAGE_KEY)
      if (stored) {
        const parsedSettings = JSON.parse(stored)
        settings.value = { ...defaultSettings, ...parsedSettings }
      }

      const storedPrefs = localStorage.getItem(PREFERENCES_STORAGE_KEY)
      if (storedPrefs) {
        const parsedPrefs = JSON.parse(storedPrefs)
        userPreferences.value = { ...defaultUserPreferences, ...parsedPrefs }
      }
    } catch (error) {
      console.error('Failed to load settings:', error)
      // 如果加载失败，使用默认设置
      resetSettings()
    }
  }

  // 保存设置
  const saveSettings = () => {
    try {
      localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(settings.value))
      localStorage.setItem(PREFERENCES_STORAGE_KEY, JSON.stringify(userPreferences.value))
      return true
    } catch (error) {
      console.error('Failed to save settings:', error)
      return false
    }
  }

  // 重置设置
  const resetSettings = () => {
    settings.value = { ...defaultSettings }
    userPreferences.value = { ...defaultUserPreferences }
    saveSettings()
  }

  // 更新语言
  const updateLanguage = (language: string) => {
    settings.value.language = language
    saveSettings()
  }

  // 更新主题
  const updateTheme = (theme: Partial<ThemeConfig>) => {
    settings.value.theme = { ...settings.value.theme, ...theme }
    saveSettings()
  }

  // 切换主题模式
  const toggleThemeMode = () => {
    const newMode = settings.value.theme.mode === 'dark' ? 'light' : 'dark'
    updateTheme({ mode: newMode })
  }

  // 更新设置
  const updateSettings = (newSettings: Partial<AppSettings>) => {
    settings.value = { ...settings.value, ...newSettings }
    saveSettings()
  }

  // 更新用户偏好
  const updateUserPreferences = (newPrefs: Partial<UserPreferences>) => {
    userPreferences.value = { ...userPreferences.value, ...newPrefs }
    saveSettings()
  }

  // 显示设置对话框
  const showSettingsDialog = () => {
    isSettingsDialogVisible.value = true
  }

  // 隐藏设置对话框
  const hideSettingsDialog = () => {
    isSettingsDialogVisible.value = false
  }

  // 获取设置值
  const getSetting = (key: keyof AppSettings) => {
    return settings.value[key]
  }

  // 获取用户偏好值
  const getUserPreference = (key: keyof UserPreferences) => {
    return userPreferences.value[key]
  }

  // 导出设置
  const exportSettings = () => {
    return {
      settings: settings.value,
      userPreferences: userPreferences.value,
      exportTime: new Date().toISOString(),
      version: '1.0',
    }
  }

  // 导入设置
  const importSettings = (data: any) => {
    try {
      if (data.settings) {
        settings.value = { ...defaultSettings, ...data.settings }
      }
      if (data.userPreferences) {
        userPreferences.value = { ...defaultUserPreferences, ...data.userPreferences }
      }
      saveSettings()
      return true
    } catch (error) {
      console.error('Failed to import settings:', error)
      return false
    }
  }

  // 检查是否为默认设置
  const isDefaultSettings = computed(() => {
    return JSON.stringify(settings.value) === JSON.stringify(defaultSettings) &&
           JSON.stringify(userPreferences.value) === JSON.stringify(defaultUserPreferences)
  })

  // 初始化
  loadSettings()

  return {
    // State
    settings,
    userPreferences,
    isSettingsDialogVisible,
    
    // Computed
    currentLanguage,
    currentTheme,
    isDarkMode,
    isDefaultSettings,
    
    // Actions
    loadSettings,
    saveSettings,
    resetSettings,
    updateLanguage,
    updateTheme,
    toggleThemeMode,
    updateSettings,
    updateUserPreferences,
    showSettingsDialog,
    hideSettingsDialog,
    getSetting,
    getUserPreference,
    exportSettings,
    importSettings,
  }
})