import { convertFileSrc, invoke } from '@tauri-apps/api/core'

export type Wallpaper = {
  id: number
  name: string
  kind: 'static' | 'live'
  category: string | null
  thumbnailPath: string
  width: number
  height: number
  duration: number | null
  fps: number | null
  fileSize: number
  favorite: boolean
  author: string | null
  license: string | null
  sourceUrl: string | null
  description: string
  tags: string
}

export type Preferences = { theme: 'dark' | 'light' | 'system'; language: '' | 'en' | 'vi'; autostart: boolean }
export type Monitor = { id: string; width: number; height: number; primary: boolean }
export type Target = { width: number; fps: number }
export type Dashboard = {
  sessions: { id: number; monitor: string; status: string; pid: number | null }[]
  profile: string
  target: Target
  game: boolean
  paused: boolean
  battery: boolean
  coreRam: number | null
  playerRam: number | null
  webviewRam: number | null
  totalRam: number | null
  coreCpu: number | null
  playerCpu: number | null
}
export type Transfer = { id: number; name: string; status: string; downloadedBytes: number; bytesPerSecond: number }
export type Provider = { id: string; name: string; url: string }
export type DayNightConfig = { enabled: boolean; periods: { minute: number; wallpaperId: number }[] }
export type Playlist = { id: number; name: string; shuffle: boolean; repeat: boolean; intervalSeconds: number; enabled: boolean; items: number[] }
export type LibraryQuery = { query: string; filter: string; category: string; page: number; sort: string }
export type UpdateStatus =
  | { status: 'disabled' | 'current' }
  | { status: 'available'; version: string }

export const imageUrl = (item: Wallpaper) => convertFileSrc(item.thumbnailPath)
export const desktop = {
  checkUpdate: () => invoke<UpdateStatus>('check_update'),
  installUpdate: (version: string) => invoke<void>('install_update', { version }),
  list: (query: LibraryQuery) => invoke<Wallpaper[]>('list_wallpapers', query),
  favorite: (id: number, enabled: boolean) => invoke<void>('favorite', { id, enabled }),
  import: () => invoke<Wallpaper[]>('pick_wallpapers'),
  apply: (id: number, monitor: string, scaling: string) => invoke<void>('apply_wallpaper', { id, monitor, scaling }),
  applyLockScreen: (id: number) => invoke<void>('apply_lock_screen', { id }),
  restore: (monitor: string) => invoke<void>('restore_wallpaper', { monitor }),
  optimize: (id: number) => invoke<void>('optimize_wallpaper', { id }),
  preview: async (id: number) => convertFileSrc(await invoke<string>('wallpaper_preview', { id })),
  monitors: () => invoke<Monitor[]>('list_monitors'),
  dashboard: () => invoke<Dashboard>('dashboard'),
  playback: (action: string) => invoke<void>('playback', { action }),
  profile: (name: string) => invoke<void>('set_profile', { name }),
  customTarget: (target: Target) => invoke<void>('set_custom_target', { target }),
  providers: () => invoke<Provider[]>('list_providers'),
  openProvider: (id: string) => invoke<void>('open_provider', { id }),
  downloads: () => invoke<Transfer[]>('list_downloads'),
  download: (url: string) => invoke<number>('enqueue_download', { url }),
  downloadAction: (id: number, action: 'cancel' | 'retry') => invoke<void>('download_action', { id, action }),
  dayNight: () => invoke<DayNightConfig>('day_night'),
  saveDayNight: (config: DayNightConfig) => invoke<void>('save_day_night', { config }),
  playlists: () => invoke<Playlist[]>('list_playlists'),
  savePlaylist: (playlist: Playlist) => invoke<number>('save_playlist', { playlist }),
  removePlaylist: (id: number) => invoke<void>('remove_playlist', { id }),
  applyPlaylist: (id: number) => invoke<void>('apply_playlist', { id }),
  preferences: () => invoke<Preferences>('preferences'),
  savePreferences: (settings: Preferences) => invoke<void>('save_preferences', { settings }),
}
export function errorText(error: unknown, fallback: string) {
  if (typeof error === 'object' && error !== null && 'message' in error && typeof error.message === 'string') {
    return error.message
  }
  return fallback
}
