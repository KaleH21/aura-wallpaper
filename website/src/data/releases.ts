import { resolve } from 'node:path'
import { loadReleases } from '../../scripts/releases.mjs'
import { asset, isPublicDesktopVersion, type Localized } from '../config/site'

export const releasePlatforms = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
} as const

export interface Release {
  version: string
  publishedAt?: string
  channel: 'stable' | 'preview'
  architecture: 'x64' | 'x86' | 'arm64' | 'universal'
  platform: keyof typeof releasePlatforms
  installerType: string
  downloadUrl: string
  fileSize: number
  sha256: string
  releaseNotes?: Localized
  signed?: boolean
}

const collator = new Intl.Collator('en', { numeric: true })
const websiteRoot = process.cwd()
const releaseAssets = await loadReleases(
  resolve(websiteRoot, 'src/data/releases.json'),
  resolve(websiteRoot, 'public/downloads'),
)
export const releases = (releaseAssets as Release[])
  .filter(({ version }) => isPublicDesktopVersion(version))
  .toSorted((a, b) => {
    const [aCore, aPrerelease] = a.version.split('-', 2)
    const [bCore, bPrerelease] = b.version.split('-', 2)
    return (
      collator.compare(bCore, aCore) ||
      Number(Boolean(aPrerelease)) - Number(Boolean(bPrerelease)) ||
      collator.compare(b.version, a.version) ||
      (b.publishedAt ?? '').localeCompare(a.publishedAt ?? '')
    )
  })

export const featuredRelease =
  releases.find(
    (item) => item.platform === 'windows' && item.channel === 'stable',
  ) ??
  releases.find((item) => item.platform === 'windows') ??
  releases[0]
export const releaseHref = (item: Release) =>
  item.downloadUrl.startsWith('/') ? asset(item.downloadUrl) : item.downloadUrl
