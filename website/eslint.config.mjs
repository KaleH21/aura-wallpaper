import js from '@eslint/js'
import astro from 'eslint-plugin-astro'
import globals from 'globals'
import tseslint from 'typescript-eslint'

export default [
  {
    ignores: [
      'dist/**',
      '.astro/**',
      'playwright-report/**',
      'test-results/**',
      '.lighthouseci/**',
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  ...(astro.configs['flat/recommended'] ?? astro.configs.recommended),
  {
    files: ['src/components/seo/SEO.astro'],
    languageOptions: {
      globals: {
        __SITE_INDEXABLE__: 'readonly',
        __GOOGLE_VERIFICATION__: 'readonly',
        __BING_VERIFICATION__: 'readonly',
      },
    },
  },
  { languageOptions: { globals: { ...globals.node, ...globals.browser } } },
  {
    files: ['**/*.astro'],
    languageOptions: { parserOptions: { parser: tseslint.parser } },
  },
]
