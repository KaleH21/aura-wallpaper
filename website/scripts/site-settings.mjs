import { readFileSync } from 'node:fs'
import { parseEnv } from 'node:util'

export function readBuildEnvironment() {
  try {
    return {
      ...parseEnv(readFileSync(new URL('../.env', import.meta.url), 'utf8')),
      ...process.env,
    }
  } catch (error) {
    if (error.code !== 'ENOENT') throw error
    return process.env
  }
}

export function getSiteSettings(env) {
  const site = env.SITE_URL?.trim()
  const base = env.SITE_BASE?.trim() || '/'
  const indexable = env.SITE_INDEXABLE === 'true'
  if (
    !/^\/(?:[A-Za-z0-9_-]+\/)*[A-Za-z0-9_-]*\/?$/.test(base) ||
    base.startsWith('//')
  ) {
    throw new Error(
      'SITE_BASE must be a root-relative directory such as /aurawallpaper/.',
    )
  }
  if (site) {
    const url = new URL(site)
    if (
      url.protocol !== 'https:' ||
      url.username ||
      url.password ||
      url.pathname !== '/' ||
      url.search ||
      url.hash
    ) {
      throw new Error(
        'SITE_URL must be an HTTPS origin. Set the path in SITE_BASE.',
      )
    }
  }
  if (indexable && !site)
    throw new Error('SITE_INDEXABLE=true requires a confirmed SITE_URL.')
  return {
    site,
    base,
    indexable,
    google: env.GOOGLE_SITE_VERIFICATION || '',
    bing: env.BING_SITE_VERIFICATION || '',
    github: env.PUBLIC_GITHUB_URL || '',
  }
}
