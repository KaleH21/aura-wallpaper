import { copyFile } from 'node:fs/promises'
import { getSiteSettings, readBuildEnvironment } from './site-settings.mjs'

if (getSiteSettings(readBuildEnvironment()).indexable) {
  await copyFile('dist/sitemap-index.xml', 'dist/sitemap.xml')
}
