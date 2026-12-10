import { test, expect } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'

test('homepage is bilingual, has keyboard tabs and filters a gallery', async ({
  page,
}) => {
  const errors: string[] = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto('./')
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(
    'Bring your desktop to life.',
  )
  await page.getByRole('tab').first().focus()
  await page.keyboard.press('ArrowRight')
  await expect(page.getByRole('tab', { selected: true })).toHaveText(
    'Live wallpapers',
  )
  await expect(page.getByRole('tabpanel')).toContainText('MPV')
  await page.getByRole('button', { name: 'Nature', exact: true }).click()
  await expect(page.getByRole('link', { name: 'Violet Divide' })).toBeHidden()
  await page.getByRole('link', { name: 'Emerald Tide' }).click()
  await expect(page.getByRole('dialog')).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(page.getByRole('link', { name: 'Emerald Tide' })).toBeFocused()
  const language = page
    .getByRole('banner')
    .getByRole('link', { name: 'Tiếng Việt' })
  await expect(language).toHaveText('')
  await language.click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'vi')
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(
    'Đánh thức desktop của bạn.',
  )
  expect(errors).toEqual([])
})

test('the new music features are discoverable from both homepages', async ({
  page,
}) => {
  await page.goto('./')
  await page.getByRole('link', { name: 'Explore the new features' }).click()
  await expect(
    page.getByRole('heading', { name: 'What’s new', level: 1 }),
  ).toBeVisible()
  await expect(
    page.getByRole('heading', { name: 'YouTube videos and playlists' }),
  ).toBeVisible()
  await expect(
    page.getByRole('link', { name: 'View Windows downloads' }),
  ).toHaveAttribute('href', /\/download\/$/)
  await page.goto('./vi/')
  await page.getByRole('link', { name: 'Xem tính năng mới' }).click()
  await expect(
    page.getByRole('heading', { name: 'Có gì mới', level: 1 }),
  ).toBeVisible()
  await expect(
    page.getByRole('heading', { name: 'Thư viện nhạc trên máy' }),
  ).toBeVisible()
})

test('works with keyboard, persistent theme, and no overflow on supported widths', async ({
  page,
}) => {
  await page.goto('./')
  const theme = page.locator('[data-theme-picker] > summary')
  await expect(theme).toHaveAccessibleName('Theme')
  await expect(theme).toHaveText('')
  await theme.focus()
  await page.keyboard.press('Enter')
  await page.getByRole('radio', { name: 'Light' }).check()
  await page.keyboard.press('Escape')
  await expect(theme).toBeFocused()
  await expect(page.getByRole('radio', { name: 'Light' })).toBeHidden()
  await page.reload()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  for (const width of [360, 390, 768, 1366, 1440, 1920, 2560]) {
    await page.setViewportSize({ width, height: 900 })
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth > window.innerWidth,
    )
    expect(overflow, `Horizontal overflow at ${width}px`).toBe(false)
  }
  expect(
    (
      await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21aa'])
        .analyze()
    ).violations,
  ).toEqual([])
  await theme.click()
  await page.getByRole('radio', { name: 'Dark' }).check()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
  await page.getByRole('radio', { name: 'System' }).check()
  await expect(page.locator('html')).not.toHaveAttribute('data-theme')
})

test('mobile homepage stays within the initial transfer budget', async ({
  page,
}, testInfo) => {
  test.skip(
    testInfo.project.name !== 'mobile',
    'The transfer budget is measured with the mobile project.',
  )
  await page.goto('./')
  const bytes = await page.evaluate(() => {
    const entries = [
      ...performance.getEntriesByType('navigation'),
      ...performance.getEntriesByType('resource'),
    ]
    return entries.reduce(
      (total, entry) =>
        total + (entry as PerformanceResourceTiming).transferSize,
      0,
    )
  })
  expect(bytes).toBeGreaterThan(0)
  expect(bytes).toBeLessThan(1024 * 1024)
})

test('documentation is readable without JavaScript and missing routes have an actual 404', async ({
  browser,
  baseURL,
}) => {
  const context = await browser.newContext({
    javaScriptEnabled: false,
    baseURL,
  })
  const page = await context.newPage()
  await page.goto('./vi/docs/installation/')
  await expect(
    page.getByRole('heading', { name: 'Cài đặt', exact: true }),
  ).toBeVisible()
  await expect(page.getByText('Get-FileHash', { exact: false })).toBeVisible()
  const response = await page.goto('./route-does-not-exist/')
  expect(response?.status()).toBe(404)
  await expect(
    page.getByRole('heading', { name: 'Page not found' }),
  ).toBeVisible()
  await context.close()
})

test('Vietnamese documentation search resolves accented and accent-free queries', async ({
  page,
}) => {
  await page.goto('./vi/docs/')
  const search = page.getByRole('searchbox', { name: 'Tìm trong tài liệu' })
  for (const query of ['tiết kiệm pin', 'tiet kiem pin']) {
    await search.fill(query)
    await search.press('Enter')
    await expect(
      page
        .locator('docs-search .results a')
        .filter({ hasText: 'Tiết kiệm pin' }),
    ).toBeVisible()
  }
  const result = await page
    .locator('docs-search .results a')
    .filter({ hasText: 'Tiết kiệm pin' })
    .getAttribute('href')
  expect(result).toMatch(/\/vi\/docs\/battery-saver\/$/)
})

test('release page never links a missing local installer', async ({
  page,
  request,
}) => {
  await page.goto('./download/')
  const installers = await page
    .locator('main a[download]')
    .evaluateAll((nodes) => nodes.map((link) => link.getAttribute('href')))
  for (const url of installers) {
    if (url)
      expect((await request.head(new URL(url, page.url()).href)).ok()).toBe(
        true,
      )
  }
  if (
    installers.length === 0 &&
    (await page
      .locator('main a[href$=".exe"], main a[href$=".zip"]')
      .count()) === 0
  ) {
    await expect(page.getByText('Public release pending')).toBeVisible()
  }
})

test('public pages hide earlier preview versions in both languages', async ({
  page,
}) => {
  for (const locale of ['', 'vi/']) {
    await page.goto(`./${locale}download/`)
    await expect(
      page.locator('main a[href*="/downloads/"][href*="/0."]'),
    ).toHaveCount(0)
    await page.goto(`./${locale}changelog/`)
    await expect(page.getByRole('heading', { name: /^0\./ })).toHaveCount(0)
    await page.goto(`./${locale}docs/getting-started/`)
    await expect(page.locator('main article .details')).not.toContainText('v0.')
  }
})
