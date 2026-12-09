import i18next from 'i18next'
import { initReactI18next } from 'react-i18next'
import en from './locales/en.json'
import vi from './locales/vi.json'

export const systemLanguage = navigator.language.startsWith('vi') ? 'vi' : 'en'
void i18next.use(initReactI18next).init({
  resources: { en: { translation: en }, vi: { translation: vi } },
  lng: systemLanguage,
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
})

export default i18next
