import { afterEach, expect, test, vi } from 'vitest'
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'
import { listen } from '@tauri-apps/api/event'
import i18n from '../../i18n'
import { music, type MusicState } from '../../services/music'
import MusicDock from './Player'
import { useMusic } from './state'

const events = vi.hoisted(() => new Map<string, (event: { payload: unknown }) => void>())
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async (name: string, receive: (event: { payload: unknown }) => void) => {
  events.set(name, receive)
  return () => events.delete(name)
}) }))

afterEach(() => {
  cleanup()
  localStorage.clear()
  useMusic.setState({ playback: undefined, position: 0 })
  vi.restoreAllMocks()
})

test('restores background playback and synchronizes later tray actions', async () => {
  await i18n.changeLanguage('en')
  const track = { id: 1, title: 'Night drive', artist: 'Aura', duration: 180, cover: null }
  const initial: MusicState = { revision: 2, status: 'playing', track, position: 36, duration: 180, volume: 65,
    shuffle: false, repeat: 'off', canNext: false, canPrevious: true, upcoming: [], remaining: 0, failure: null }
  vi.spyOn(music, 'state').mockResolvedValue(initial)
  const action = vi.spyOn(music, 'action').mockResolvedValue()
  const open = vi.spyOn(music, 'window').mockResolvedValue()
  const view = render(<MusicDock />)

  expect(await screen.findByText('Night drive')).toBeTruthy()
  expect(screen.getByText('0:36')).toBeTruthy()
  fireEvent.click(screen.getByRole('button', { name: 'Pause' }))
  expect(action).toHaveBeenCalledWith({ kind: 'toggle' })
  fireEvent.click(screen.getByRole('button', { name: 'Open mini player' }))
  expect(open).toHaveBeenCalledWith('mini')

  act(() => {
    events.get('music-state')?.({ payload: { ...initial, revision: 3, status: 'paused', position: 38 } })
    events.get('music-position')?.({ payload: { revision: 2, position: 99 } })
  })
  expect(screen.getByRole('button', { name: 'Play' })).toBeTruthy()
  expect(screen.getByText('0:38')).toBeTruthy()
  view.unmount()
  await vi.waitFor(() => expect(events.size).toBe(0))
  expect(listen).toHaveBeenCalledTimes(2)
})
