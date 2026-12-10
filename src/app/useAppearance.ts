import { useEffect } from 'react'
import i18n, { systemLanguage } from '../i18n'
import type { Preferences } from '../services/desktop'

export function useAppearance({ language, theme }: Pick<Preferences, 'language' | 'theme'>) {
  useEffect(() => {
    void i18n.changeLanguage(language || systemLanguage)
    document.documentElement.lang = language || systemLanguage
    const dark = matchMedia('(prefers-color-scheme: dark)')
    const apply = () => { document.documentElement.dataset.theme = theme === 'system' ? (dark.matches ? 'dark' : 'light') : theme }
    apply()
    dark.addEventListener('change', apply)
    return () => dark.removeEventListener('change', apply)
  }, [language, theme])
}
