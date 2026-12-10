import { useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import { create } from 'zustand'
import { music, type MusicState } from '../../services/music'

export const useMusic = create<{ playback?: MusicState; position: number }>(() => ({ position: 0 }))

export function useMusicSubscription() {
  useEffect(() => {
    let active = true
    function update(playback: MusicState) {
      if (!active || !playback) return
      const prior = useMusic.getState().playback
      if (!prior || playback.revision >= prior.revision) useMusic.setState({ playback, position: playback.position })
    }
    const state = listen<MusicState>('music-state', event => update(event.payload))
    const progress = listen<{ revision: number; position: number }>('music-position', ({ payload }) => {
      if (active && useMusic.getState().playback?.revision === payload.revision) useMusic.setState({ position: payload.position })
    })
    void Promise.allSettled([state, progress]).then(() => {
      if (active) return music.state().then(update, () => undefined)
    })
    return () => {
      active = false
      for (const subscription of [state, progress]) void subscription.then(unlisten => unlisten(), () => undefined)
    }
  }, [])
}
