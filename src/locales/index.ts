import zhCN from './zh-CN'
import enUS from './en-US'

export const locales = {
  'zh-CN': zhCN,
  'en-US': enUS,
}

export const supportedLocales = [
  { key: 'zh-CN', name: '简体中文', flag: '🇨🇳' },
  { key: 'en-US', name: 'English (US)', flag: '🇺🇸' },
]

export const defaultLocale = 'zh-CN'

export default locales