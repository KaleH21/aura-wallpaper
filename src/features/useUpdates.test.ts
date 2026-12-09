import { act, cleanup, renderHook } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { desktop } from '../services/desktop'
import { useUpdates } from './useUpdates'

vi.mock('../services/desktop', () => ({
  desktop: { checkUpdate: vi.fn(), installUpdate: vi.fn() },
}))

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  vi.resetAllMocks()
})

it('checks automatically and installs only the version the user confirms', async () => {
  vi.useFakeTimers()
  const notify = vi.fn()
  vi.mocked(desktop.checkUpdate).mockResolvedValue({ status: 'available', version: '0.1.3' })
  vi.mocked(desktop.installUpdate).mockResolvedValue(undefined)
  const { result } = renderHook(() => useUpdates(notify))

  await act(async () => { await vi.advanceTimersByTimeAsync(3000) })
  expect(notify).toHaveBeenCalledWith('0.1.3')
  expect(desktop.installUpdate).not.toHaveBeenCalled()

  await act(async () => { await result.current.install() })
  expect(desktop.installUpdate).toHaveBeenCalledWith('0.1.3')
})

it('clears the offer after a failed install so retry checks the feed again', async () => {
  const notify = vi.fn()
  vi.mocked(desktop.checkUpdate).mockResolvedValueOnce({ status: 'available', version: '0.1.3' })
    .mockResolvedValueOnce({ status: 'available', version: '0.1.4' })
  vi.mocked(desktop.installUpdate).mockRejectedValue('UPDATE_CHANGED')
  const { result } = renderHook(() => useUpdates(notify))

  await act(async () => { await result.current.check() })
  await act(async () => { await result.current.install() })
  expect(result.current.failed).toBe(true)
  expect(result.current.result).toBeUndefined()

  await act(async () => { await result.current.check() })
  expect(result.current.result).toEqual({ status: 'available', version: '0.1.4' })
})
