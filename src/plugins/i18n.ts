import { createI18n } from 'vue-i18n'
import { locales, defaultLocale } from '../locales'

// 获取浏览器语言或本地存储的语言设置
const getInitialLocale = (): string => {
  // 优先使用本地存储的设置
  const stored = localStorage.getItem('redis-manager-settings')
  if (stored) {
    try {
      const settings = JSON.parse(stored)
      if (settings.language && Object.keys(locales).includes(settings.language)) {
        return settings.language
      }
    } catch {
      // 忽略解析错误
    }
  }

  // 其次使用浏览器语言
  const browserLocale = navigator.language
  
  // 检查是否有完全匹配的语言
  if (Object.keys(locales).includes(browserLocale)) {
    return browserLocale
  }
  
  // 检查是否有语言代码匹配（如 zh-CN 和 zh）
  const languageCode = browserLocale.split('-')[0]
  const matchedLocale = Object.keys(locales).find(locale => 
    locale.startsWith(languageCode)
  )
  
  return matchedLocale || defaultLocale
}

const i18n = createI18n({
  legacy: false, // 使用 Composition API 模式
  locale: getInitialLocale(),
  fallbackLocale: defaultLocale,
  messages: locales,
  globalInjection: true, // 全局注入 $t 函数
  warnHtmlMessage: false, // 禁用 HTML 消息警告
})

export default i18n

// 导出切换语言的工具函数
export const setLocale = (locale: string) => {
  if (Object.keys(locales).includes(locale)) {
    i18n.global.locale.value = locale as 'zh-CN' | 'en-US'
    
    // 更新 HTML lang 属性
    document.documentElement.lang = locale
    
    // 可以在这里添加其他语言切换相关的逻辑
    // 比如更新日期格式、数字格式等
  }
}

// 获取当前语言
export const getCurrentLocale = () => {
  return i18n.global.locale.value
}

// 获取支持的语言列表
export const getSupportedLocales = () => {
  return Object.keys(locales)
}

// 检查是否支持某个语言
export const isLocaleSupported = (locale: string) => {
  return Object.keys(locales).includes(locale)
}