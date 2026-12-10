import { create } from 'zustand'

export type Page = 'overview' | 'library' | 'live' | 'static' | 'favorites' | 'recent' | 'performance' | 'settings' | 'about' | 'playlists' | 'discover' | 'downloads' | 'music'
export type MusicSource = 'local' | 'youtube'

export const useWorkspace = create<{
  page: Page
  query: string
  musicSource: MusicSource
  layout: 'grid' | 'list'
  setPage: (page: Page) => void
  setQuery: (query: string) => void
  setMusicSource: (musicSource: MusicSource) => void
  setLayout: (layout: 'grid' | 'list') => void
}>(set => ({
  page: 'overview',
  query: '',
  musicSource: 'local',
  layout: 'grid',
  setPage: page => set({ page, query: '' }),
  setQuery: query => set({ query }),
  setMusicSource: musicSource => set({ musicSource }),
  setLayout: layout => set({ layout }),
}))
