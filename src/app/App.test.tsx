import { afterEach, expect, test, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import i18n from '../i18n'
import { desktop, type Wallpaper } from '../services/desktop'
import { useWorkspace } from '../stores/workspace'
import { App } from './App'

vi.mock('@tauri-apps/api/event', () => ({ listen: () => Promise.resolve(() => undefined) }))
vi.mock('../services/desktop', async importOriginal => {
  const real = await importOriginal<typeof import('../services/desktop')>()
  return {
    ...real, imageUrl: () => '/sample.jpg',
    desktop: { ...real.desktop, list: vi.fn(), favorite: vi.fn(), apply: vi.fn(), preferences: vi.fn() },
  }
})

const sample: Wallpaper = {
  id: 7, name: 'Violet Divide', kind: 'static', category: 'nature', thumbnailPath: 'sample.jpg', width: 1600,
  height: 900, duration: null, fps: null, fileSize: 2000, favorite: false, author: null, license: null,
  sourceUrl: null, description: '', tags: '',
}

afterEach(() => { cleanup(); vi.resetAllMocks() })

async function setup() {
  await i18n.changeLanguage('en')
  vi.stubGlobal('matchMedia', () => ({ matches: true, addEventListener() {}, removeEventListener() {} }))
  useWorkspace.setState({ page: 'overview', query: '', layout: 'grid' })
  vi.mocked(desktop.preferences).mockResolvedValue({ theme: 'dark', language: 'en', autostart: false })
  vi.mocked(desktop.list).mockResolvedValue([sample])
  vi.mocked(desktop.apply).mockResolvedValue()
  render(<App />)
  return screen.findByRole('heading', { name: 'Violet Divide' })
}

test('applies the featured wallpaper through the desktop service', async () => {
  await setup()
  fireEvent.click(screen.getByRole('button', { name: 'Apply wallpaper' }))
  expect(desktop.apply).toHaveBeenCalledWith(7, '', 'fill')
  expect(await screen.findByText('Wallpaper applied')).toBeTruthy()
})

test('filters the library by favorites through IPC', async () => {
  await setup()
  vi.mocked(desktop.list).mockResolvedValue([])
  fireEvent.click(screen.getByRole('button', { name: 'Favorites' }))
  expect(await screen.findByText('No wallpapers found')).toBeTruthy()
  expect(desktop.list).toHaveBeenLastCalledWith({ query: '', filter: 'favorites', category: '', page: 0, sort: 'newest' })
})
