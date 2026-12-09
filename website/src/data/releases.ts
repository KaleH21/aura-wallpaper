import manifest from './releases.json'
import { asset, type Localized } from '../config/site'

export interface Release {
  version: string
  publishedAt: string
  channel: 'stable' | 'preview'
  architecture: 'x64' | 'x86' | 'arm64'
  platform: 'windows'
  installerType: 'nsis' | 'exe'
  downloadUrl: string
  fileSize: number
  sha256: string
  releaseNotes: Localized
  signed: boolean
}

export const releases = (manifest as Release[]).toSorted(
  (a, b) =>
    b.publishedAt.localeCompare(a.publishedAt) ||
    b.version.localeCompare(a.version, 'en', { numeric: true }),
)

export const featuredRelease =
  releases.find((item) => item.channel === 'stable') ?? releases[0]
export const releaseHref = (item: Release) =>
  item.downloadUrl.startsWith('/') ? asset(item.downloadUrl) : item.downloadUrl
