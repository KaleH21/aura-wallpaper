import { defineConfig } from 'astro/config'
import sitemap from '@astrojs/sitemap'
import tailwind from '@tailwindcss/vite'
import {
  getSiteSettings,
  readBuildEnvironment,
} from './scripts/site-settings.mjs'

const settings = getSiteSettings(readBuildEnvironment())

export default defineConfig({
  output: 'static',
  site: settings.site,
  base: settings.base,
  trailingSlash: 'always',
  build: { format: 'directory', inlineStylesheets: 'never' },
  markdown: { syntaxHighlight: false },
  security: {
    csp: {
      directives: [
        "default-src 'self'",
        "img-src 'self' data:",
        "worker-src 'self' blob:",
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
      ],
      scriptDirective: { resources: ["'self'", "'wasm-unsafe-eval'"] },
    },
  },
  integrations: settings.indexable
    ? [
        sitemap({
          filter: (url) => !/\/release-prep\/?$/.test(new URL(url).pathname),
        }),
      ]
    : [],
  vite: {
    plugins: [tailwind()],
    define: {
      __SITE_INDEXABLE__: JSON.stringify(settings.indexable),
      __GOOGLE_VERIFICATION__: JSON.stringify(settings.google),
      __BING_VERIFICATION__: JSON.stringify(settings.bing),
      __GITHUB_URL__: JSON.stringify(settings.github),
    },
  },
})
