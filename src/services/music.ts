import { convertFileSrc, invoke } from '@tauri-apps/api/core'

export type Track = { id: number; title: string; artist: string | null; duration: number | null; cover: string | null }
export type MusicFilter = { query: string; playlistId: number | null }
export type MusicPlaylist = { id: number; name: string }
export type Repeat = 'off' | 'all' | 'one'
export type MusicState = {
  revision: number
  status: 'loading' | 'playing' | 'paused' | 'stopped'
  track: Track | null
  position: number
  duration: number | null
  volume: number
  shuffle: boolean
  repeat: Repeat
  canNext: boolean
  canPrevious: boolean
  upcoming: Track[]
  remaining: number
  failure: string | null
}
export type MusicAction =
  | { kind: 'toggle' | 'play' | 'pause' | 'stop' | 'next' | 'previous' }
  | { kind: 'playFrom'; id: number; filter: MusicFilter }
  | { kind: 'seek'; seconds: number }
  | { kind: 'volume'; value: number }
  | { kind: 'shuffle'; enabled: boolean }
  | { kind: 'repeat'; mode: Repeat }
  | { kind: 'enqueue'; id: number; next: boolean }
  | { kind: 'jump' | 'delete' | 'refresh'; id: number }
export type PlaylistEdit =
  | { kind: 'create'; name: string }
  | { kind: 'rename'; id: number; name: string }
  | { kind: 'delete'; id: number }
  | { kind: 'add' | 'remove'; id: number; trackId: number }
export type ImportReport = { added: number; duplicates: number; failures: { file: string; error: unknown }[] }
export type YouTubeLink = { id: number; kind: 'video' | 'playlist'; name: string; youtubeId: string; embedUrl: string }

export const music = {
  state: () => invoke<MusicState>('music_state'),
  action: (action: MusicAction) => invoke<void>('music_action', { action }),
  tracks: (filter: MusicFilter, page: number) => invoke<Track[]>('music_tracks', { filter, page }),
  import: () => invoke<ImportReport>('music_import'),
  relink: (id: number) => invoke<boolean>('music_relink', { id }),
  playlists: () => invoke<MusicPlaylist[]>('music_playlists'),
  editPlaylist: (edit: PlaylistEdit) => invoke<number | null>('music_playlist_edit', { edit }),
  window: (action: 'mini' | 'main' | 'pin' | 'close', pinned?: boolean) => invoke<void>('music_window', { action, pinned }),
}

export const youtube = {
  links: () => invoke<YouTubeLink[]>('youtube_links'),
  embedReady: () => invoke<boolean>('youtube_embed_ready'),
  save: (url: string, name: string) => invoke<YouTubeLink>('save_youtube_link', { url, name }),
  open: (id: number) => invoke<void>('open_youtube_link', { id }),
  remove: (id: number) => invoke<void>('remove_youtube_link', { id }),
}

export const coverUrl = (path: string) => convertFileSrc(path)

export function trackTime(seconds: number | null) {
  if (seconds === null) return '—'
  const whole = Math.max(0, Math.floor(seconds))
  const minutes = Math.floor(whole / 60)
  return `${minutes}:${String(whole % 60).padStart(2, '0')}`
}
