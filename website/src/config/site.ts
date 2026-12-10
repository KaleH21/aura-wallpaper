export const product = 'AuraWallpaper'
export const desktopVersion = '1.0.2'
export const locales = ['en', 'vi'] as const
export type Locale = (typeof locales)[number]
export type Localized<T = string> = Record<Locale, T>

export function isPublicDesktopVersion(version: string) {
  return Number(version.split('.')[0]) >= 1 && !version.startsWith('1.0.0-')
}

export function asset(path: string) {
  return `${import.meta.env.BASE_URL.replace(/\/$/, '')}/${path.replace(/^\//, '')}`
}

export function localPath(locale: Locale, path = '') {
  const suffix = path.replace(/^\/+|\/+$/g, '')
  const localized = [locale === 'vi' ? 'vi' : '', suffix]
    .filter(Boolean)
    .join('/')
  return asset(localized ? localized + '/' : '')
}

export function githubUrl(value = __GITHUB_URL__) {
  if (!value) return undefined
  try {
    const url = new URL(value)
    if (
      url.origin === 'https://github.com' &&
      !url.username &&
      !url.password &&
      /^\/[\w.-]+\/[\w.-]+\/?$/.test(url.pathname)
    )
      return url.href
  } catch {
    return undefined
  }
}
