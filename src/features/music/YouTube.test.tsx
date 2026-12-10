import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import i18n from '../../i18n'
import YouTube from './YouTube'

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), hidden: undefined as (() => void) | undefined, unlisten: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }))
vi.mock('@tauri-apps/api/event', () => ({ listen: async (_event: string, handler: () => void) => { mocks.hidden = handler; return mocks.unlisten } }))

const video = { id: 1, kind: 'video', youtubeId: 'M7lc1UVf-VE', name: 'Focus music', embedUrl: 'https://www.youtube.com/embed/M7lc1UVf-VE' }

afterEach(() => { cleanup(); vi.resetAllMocks(); mocks.hidden = undefined })

test('saves a link and removes the visible player when the window loses focus', async () => {
  await i18n.changeLanguage('en')
  mocks.invoke.mockImplementation(async command => command === 'youtube_links' ? []
    : command === 'save_youtube_link' ? video : true)
  const view = render(<YouTube />)
  await screen.findByText('Paste a YouTube link to add your first video or playlist.')
  const url = 'https://youtu.be/M7lc1UVf-VE'
  fireEvent.change(screen.getByLabelText('YouTube video or playlist link'), { target: { value: url } })
  fireEvent.change(screen.getByLabelText('Name (optional)'), { target: { value: video.name } })
  fireEvent.click(screen.getByRole('button', { name: 'Save link' }))
  const play = await screen.findByRole('button', { name: 'Play · Focus music' })
  expect(mocks.invoke).toHaveBeenCalledWith('save_youtube_link', { url, name: video.name })
  expect(screen.queryByTitle('YouTube player · Focus music')).toBeNull()
  fireEvent.click(play)
  expect((await screen.findByTitle('YouTube player · Focus music')).getAttribute('src')).toBe(video.embedUrl)
  act(() => { mocks.hidden?.() })
  expect(screen.queryByTitle('YouTube player · Focus music')).toBeNull()
  view.unmount()
  await vi.waitFor(() => expect(mocks.unlisten).toHaveBeenCalledOnce())
})

test('opens YouTube in the browser when WebView2 cannot identify the embed', async () => {
  await i18n.changeLanguage('en')
  mocks.invoke.mockImplementation(async command => command === 'youtube_links' ? [video] : false)
  render(<YouTube />)
  fireEvent.click(await screen.findByRole('button', { name: 'Play · Focus music' }))
  expect(await screen.findByText(/playback is unavailable in this WebView/)).toBeTruthy()
  expect(screen.queryByTitle('YouTube player · Focus music')).toBeNull()
  fireEvent.click(screen.getByRole('button', { name: /^Open on YouTube$/ }))
  expect(mocks.invoke).toHaveBeenCalledWith('open_youtube_link', { id: video.id })
})
