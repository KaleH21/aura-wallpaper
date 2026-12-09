import { create } from 'zustand'

export type Page = 'overview' | 'library' | 'live' | 'static' | 'favorites' | 'recent' | 'performance' | 'settings' | 'about' | 'playlists' | 'discover' | 'downloads'

export const useWorkspace = create<{
  page: Page
  query: string
  layout: 'grid' | 'list'
  setPage: (page: Page) => void
  setQuery: (query: string) => void
  setLayout: (layout: 'grid' | 'list') => void
}>(set => ({
  page: 'overview',
  query: '',
  layout: 'grid',
  setPage: page => set({ page, query: '' }),
  setQuery: query => set({ query }),
  setLayout: layout => set({ layout }),
}))
