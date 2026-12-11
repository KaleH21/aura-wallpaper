import { afterEach, expect, test, vi } from 'vitest'
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import i18n from '../i18n'
import { desktop, type Wallpaper } from '../services/desktop'
import { useWorkspace } from '../stores/workspace'
import { App } from './App'

vi.mock('@tauri-apps/api/event', () => ({ listen: () => Promise.resolve(() => undefined) }))
vi.mock('../services/desktop', async importOriginal => {
  const real = await importOriginal<typeof import('../services/desktop')>()
  return {
    ...real, imageUrl: () => '/sample.jpg',
    desktop: {
      ...real.desktop, list: vi.fn(), favorite: vi.fn(), apply: vi.fn(), preferences: vi.fn(),
      monitors: vi.fn(), preview: vi.fn(), applyLockScreen: vi.fn(),
      checkUpdate: vi.fn(), installUpdate: vi.fn(),
    },
  }
})

const sample: Wallpaper = {
  id: 7, name: 'Violet Divide', kind: 'static', category: 'nature', thumbnailPath: 'sample.jpg', width: 1600,
  height: 900, duration: null, fps: null, fileSize: 2000, favorite: false, author: null, license: null,
  sourceUrl: null, description: '', tags: '',
}

afterEach(() => { cleanup(); vi.useRealTimers(); vi.resetAllMocks() })

async function mockWorkspace() {
  await i18n.changeLanguage('en')
  vi.stubGlobal('matchMedia', () => ({ matches: true, addEventListener() {}, removeEventListener() {} }))
  useWorkspace.setState({ page: 'overview', query: '', layout: 'grid' })
  vi.mocked(desktop.preferences).mockResolvedValue({ theme: 'dark', language: 'en', autostart: false })
  vi.mocked(desktop.list).mockResolvedValue([sample])
  vi.mocked(desktop.apply).mockResolvedValue()
  vi.mocked(desktop.monitors).mockResolvedValue([])
}

async function setup() {
  await mockWorkspace()
  render(<App />)
  return screen.findByRole('heading', { name: 'Violet Divide' })
}

test('opens the matching music source from the home release highlights', async () => {
  await setup()
  expect(screen.getByRole('heading', { name: 'New in Aura 1.0.3' })).toBeTruthy()
  fireEvent.click(screen.getByRole('button', { name: /^Open YouTube$/ }))
  const sources = await screen.findByRole('navigation', { name: 'Music sources' })
  expect(within(sources).getByRole('button', { name: 'YouTube' }).getAttribute('aria-pressed')).toBe('true')
})

function mockShowModal() {
  const prototype = HTMLDialogElement.prototype
  const descriptor = Object.getOwnPropertyDescriptor(prototype, 'showModal')
  Object.defineProperty(prototype, 'showModal', {
    configurable: true,
    value(this: HTMLDialogElement) { this.open = true },
  })
  return () => {
    if (descriptor) Object.defineProperty(prototype, 'showModal', descriptor)
    else Reflect.deleteProperty(prototype, 'showModal')
  }
}

test('shows the startup logo until the initial library request settles', async () => {
  await mockWorkspace()
  let finish: ((items: Wallpaper[]) => void) | undefined
  vi.mocked(desktop.list).mockImplementationOnce(() => new Promise(resolve => { finish = resolve }))
  render(<App />)
  expect(screen.getByRole('status').textContent).toContain('Opening AuraWallpaper')
  expect(screen.queryByRole('navigation')).toBeNull()
  await vi.waitFor(() => expect(desktop.list).toHaveBeenCalled())
  finish?.([sample])
  expect(await screen.findByRole('heading', { name: 'Violet Divide' })).toBeTruthy()
  const splash = screen.getByText('Opening AuraWallpaper…').closest('[aria-hidden="true"]')
  expect(splash).toBeTruthy()
  if (splash) fireEvent.animationEnd(splash)
  expect(screen.queryByText('Opening AuraWallpaper…')).toBeNull()
})

test('opens the workspace if a startup request is slow', async () => {
  await mockWorkspace()
  vi.useFakeTimers()
  vi.mocked(desktop.preferences).mockReturnValueOnce(new Promise(() => {}))
  render(<App />)
  expect(screen.getByRole('status').textContent).toContain('Opening AuraWallpaper')
  await act(() => vi.advanceTimersByTimeAsync(1200))
  expect(screen.getByRole('navigation')).toBeTruthy()
  expect(screen.getByText('Opening AuraWallpaper…').closest('[aria-hidden="true"]')).toBeTruthy()
})

test('applies the featured wallpaper through the desktop service', async () => {
  await setup()
  fireEvent.click(screen.getByRole('button', { name: 'Apply wallpaper' }))
  expect(desktop.apply).toHaveBeenCalledWith(7, '', 'fill')
  expect(await screen.findByText('Wallpaper applied')).toBeTruthy()
})

test.each([
  ['static', 'Set lock screen picture'],
  ['live', 'Use still frame on lock screen'],
] as const)('sets a lock screen picture from a %s library item', async (kind, label) => {
  await mockWorkspace()
  vi.mocked(desktop.list).mockResolvedValue([{ ...sample, kind }])
  vi.mocked(desktop.preview).mockResolvedValue('')
  vi.mocked(desktop.applyLockScreen).mockResolvedValue()
  const restoreDialog = mockShowModal()
  try {
    render(<App />)
    fireEvent.click(await screen.findByRole('button', { name: 'Details' }))
    const details = await screen.findByRole('dialog')
    fireEvent.click(within(details).getByRole('button', { name: label }))
    expect(desktop.applyLockScreen).toHaveBeenCalledWith(7)
    expect(desktop.apply).not.toHaveBeenCalled()
    expect(await within(details).findByText('Lock screen picture updated')).toBeTruthy()
  } finally {
    restoreDialog()
  }
})

test('loads a muted live preview only in Details and unloads it when closed', async () => {
  await mockWorkspace()
  vi.mocked(desktop.list).mockResolvedValue([{ ...sample, kind: 'live' }])
  vi.mocked(desktop.preview).mockResolvedValue('/preview.mp4')
  vi.spyOn(HTMLMediaElement.prototype, 'pause').mockImplementation(() => {})
  vi.spyOn(HTMLMediaElement.prototype, 'load').mockImplementation(() => {})
  const restoreDialog = mockShowModal()
  try {
    render(<App />)
    await screen.findByRole('heading', { name: 'Violet Divide' })
    expect(desktop.preview).not.toHaveBeenCalled()
    fireEvent.click(screen.getByRole('button', { name: 'Details' }))
    const video = await screen.findByLabelText('Violet Divide', { selector: 'video' })
    expect(video).toBeInstanceOf(HTMLVideoElement)
    expect(video.getAttribute('src')).toBe('/preview.mp4')
    expect(video.hasAttribute('autoplay')).toBe(false)
    expect((video as HTMLVideoElement).muted).toBe(true)
    fireEvent(screen.getByRole('dialog'), new Event('close'))
    await vi.waitFor(() => expect(video.hasAttribute('src')).toBe(false))
  } finally {
    restoreDialog()
    vi.restoreAllMocks()
  }
})

test('marks the update bell after the automatic check and installs only on request', async () => {
  await mockWorkspace()
  vi.useFakeTimers()
  vi.mocked(desktop.checkUpdate).mockResolvedValue({ status: 'available', version: '1.0.2' })
  vi.mocked(desktop.installUpdate).mockResolvedValue(undefined)
  const restoreDialog = mockShowModal()
  try {
    render(<App />)
    await act(() => vi.advanceTimersByTimeAsync(3000))
    expect(desktop.checkUpdate).toHaveBeenCalledTimes(1)
    expect(desktop.installUpdate).not.toHaveBeenCalled()
    fireEvent.click(screen.getByRole('button', { name: 'Update notifications, version 1.0.2 available' }))
    const notifications = within(screen.getByRole('dialog', { name: 'Update notifications' }))
    expect(notifications.getByRole('status').textContent).toBe('Version 1.0.2 is available.')
    await act(async () => fireEvent.click(notifications.getByRole('button', { name: 'Download and install' })))
    expect(desktop.installUpdate).toHaveBeenCalledWith('1.0.2')
    expect(desktop.checkUpdate).toHaveBeenCalledTimes(1)
  } finally {
    restoreDialog()
  }
})

test('filters the library by favorites through IPC', async () => {
  await setup()
  vi.mocked(desktop.list).mockResolvedValue([])
  fireEvent.click(screen.getByRole('button', { name: 'Favorites' }))
  expect(await screen.findByText('No wallpapers found')).toBeTruthy()
  expect(desktop.list).toHaveBeenLastCalledWith({ query: '', filter: 'favorites', category: '', page: 0, sort: 'newest' })
})

test('offers a retry when loading the library fails', async () => {
  await setup()
  vi.mocked(desktop.list).mockRejectedValueOnce(new Error('Library unavailable'))
  fireEvent.click(screen.getByRole('button', { name: 'My Library' }))
  expect((await screen.findByRole('alert')).textContent).toBe('Library unavailable')
  expect(screen.queryByText('No wallpapers found')).toBeNull()
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }))
  expect(await screen.findByRole('heading', { name: 'Violet Divide' })).toBeTruthy()
  expect(screen.queryByRole('alert')).toBeNull()
})

test('keeps the current cards visible while filtering', async () => {
  await setup()
  fireEvent.click(screen.getByRole('button', { name: 'My Library' }))
  await screen.findByRole('heading', { name: 'Violet Divide' })
  let finish: ((items: Wallpaper[]) => void) | undefined
  vi.mocked(desktop.list).mockImplementationOnce(() => new Promise(resolve => { finish = resolve }))
  fireEvent.change(screen.getByRole('combobox', { name: 'Category' }), { target: { value: 'anime' } })
  expect(screen.getByRole('heading', { name: 'Violet Divide' })).toBeTruthy()
  await vi.waitFor(() => expect(desktop.list).toHaveBeenLastCalledWith(expect.objectContaining({ category: 'anime' })))
  finish?.([])
  expect(await screen.findByText('No wallpapers found')).toBeTruthy()
  fireEvent.click(screen.getByRole('button', { name: 'Clear filters' }))
  expect(await screen.findByRole('heading', { name: 'Violet Divide' })).toBeTruthy()
})
