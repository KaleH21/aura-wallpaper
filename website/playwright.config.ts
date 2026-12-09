import { defineConfig, devices } from '@playwright/test'
import {
  getSiteSettings,
  readBuildEnvironment,
} from './scripts/site-settings.mjs'

const port = Number(process.env.WEBSITE_TEST_PORT || 4322)
const base =
  getSiteSettings(readBuildEnvironment()).base.replace(/\/$/, '') + '/'
const baseURL = `http://127.0.0.1:${port}${base}`

export default defineConfig({
  testDir: './tests',
  testMatch: '**/*.spec.ts',
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  use: { baseURL, trace: 'retain-on-failure' },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
    { name: 'mobile', use: { ...devices['Pixel 7'] } },
  ],
  webServer: {
    command: 'node scripts/serve-dist.mjs',
    url: baseURL,
    timeout: 30000,
    reuseExistingServer: false,
  },
})
