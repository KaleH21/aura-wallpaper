import { createHash } from 'node:crypto'
import { createReadStream } from 'node:fs'
import { open, readFile, readdir, stat } from 'node:fs/promises'
import { posix, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

export const manifestPath = fileURLToPath(
  new URL('../src/data/releases.json', import.meta.url),
)
export const downloadDirectory = fileURLToPath(
  new URL('../public/downloads/', import.meta.url),
)
export const safeExecutableName = /^[A-Za-z0-9][A-Za-z0-9._-]*\.exe$/i
const versionPattern =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][\da-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][\da-zA-Z-]*))*))?$/
const machines = { x64: 0x8664, x86: 0x14c, arm64: 0xaa64 }
const platformTypes = {
  windows: { exe: '.exe', nsis: '.exe', msi: '.msi', zip: '.zip' },
  macos: { dmg: '.dmg', pkg: '.pkg', zip: '.zip' },
  linux: {
    appimage: '.appimage',
    deb: '.deb',
    rpm: '.rpm',
    'tar.gz': '.tar.gz',
  },
}
const platformArchitectures = {
  windows: ['x64', 'x86', 'arm64'],
  macos: ['x64', 'arm64', 'universal'],
  linux: ['x64', 'x86', 'arm64'],
}
const safeName = /^[A-Za-z0-9][A-Za-z0-9._-]*$/

function validTarget(platform, version, architecture) {
  return (
    Object.hasOwn(platformTypes, platform) &&
    versionPattern.test(version) &&
    platformArchitectures[platform].includes(architecture)
  )
}

function assert(condition, message) {
  if (!condition) throw new Error(message)
}

export function validateManifest(releases) {
  assert(Array.isArray(releases), 'Expected a release array.')
  const urls = new Set()
  for (const release of releases) {
    assert(release && typeof release === 'object', 'Expected release metadata.')
    const {
      version,
      publishedAt,
      channel,
      architecture,
      platform,
      installerType,
      downloadUrl,
      fileSize,
      sha256,
      releaseNotes,
      signed,
    } = release
    assert(
      typeof version === 'string' && versionPattern.test(version),
      'Invalid release version.',
    )
    assert(
      publishedAt === undefined ||
        (typeof publishedAt === 'string' &&
          /^\d{4}-\d{2}-\d{2}$/.test(publishedAt) &&
          Number.isFinite(Date.parse(publishedAt)) &&
          new Date(publishedAt).toISOString().startsWith(publishedAt)),
      'Invalid release date.',
    )
    assert(
      channel === 'stable' || channel === 'preview',
      'Invalid release channel.',
    )
    assert(
      channel !== 'stable' || !version.includes('-'),
      'Stable releases require a stable version.',
    )
    assert(
      validTarget(platform, version, architecture),
      'Invalid release platform or architecture.',
    )
    assert(
      Object.hasOwn(platformTypes[platform], installerType),
      'Invalid installer type.',
    )
    assert(
      (signed === undefined || typeof signed === 'boolean') &&
        Number.isSafeInteger(fileSize) &&
        fileSize > 0 &&
        typeof sha256 === 'string' &&
        /^[a-f0-9]{64}$/.test(sha256),
      'Invalid installer signature status, size, or checksum.',
    )
    assert(
      releaseNotes === undefined ||
        ['en', 'vi'].every(
          (locale) =>
            typeof releaseNotes?.[locale] === 'string' &&
            releaseNotes[locale].trim().length > 0 &&
            releaseNotes[locale].length <= 4000,
        ),
      'Provide concise English and Vietnamese release notes.',
    )
    assert(
      typeof downloadUrl === 'string' && isSafeUrl(release),
      'Installer URL must match its platform, version, architecture and file type.',
    )
    assert(!urls.has(downloadUrl.toLowerCase()), 'Duplicate installer URL.')
    urls.add(downloadUrl.toLowerCase())
  }
  return releases
}

function isSafeUrl({
  downloadUrl: value,
  platform,
  version,
  architecture,
  installerType,
}) {
  const extension = platformTypes[platform][installerType]
  if (value.startsWith('/downloads/')) {
    const parts = value.slice('/downloads/'.length).split('/')
    const name = parts.at(-1)
    return (
      safeName.test(name) &&
      !name.includes('..') &&
      name.toLowerCase().endsWith(extension) &&
      (parts.length === 1
        ? platform === 'windows'
        : parts.length === 4 &&
          parts[0] === platform &&
          parts[1] === version &&
          parts[2] === architecture)
    )
  }
  try {
    const url = new URL(value)
    return (
      url.protocol === 'https:' &&
      !url.username &&
      !url.password &&
      !url.search &&
      !url.hash &&
      url.hostname.includes('.') &&
      !url.hostname.endsWith('.localhost') &&
      url.pathname.toLowerCase().endsWith(extension) &&
      !/[\\\s]/.test(value)
    )
  } catch {
    return false
  }
}

export async function inspectExecutable(
  path,
  architecture,
  installerType = 'exe',
) {
  const { size } = await stat(path)
  assert(size >= 128, 'The installer is too small to be a Windows executable.')
  const handle = await open(path, 'r')
  let detectedType = 'exe'
  try {
    const dos = Buffer.alloc(64)
    const pe = Buffer.alloc(26)
    await handle.read(dos, 0, dos.length, 0)
    const offset = dos.readUInt32LE(60)
    assert(
      dos.toString('ascii', 0, 2) === 'MZ' &&
        offset >= 64 &&
        offset + pe.length <= size,
      'Invalid Windows executable header.',
    )
    await handle.read(pe, 0, pe.length, offset)
    const machine = pe.readUInt16LE(4)
    assert(
      pe.readUInt32LE(0) === 0x4550 &&
        Object.values(machines).includes(machine),
      'Invalid Windows PE header.',
    )
    const flags = pe.readUInt16LE(22)
    assert(
      flags & 0x0002 && !(flags & 0x2000),
      'Expected a Windows application executable.',
    )
    if (installerType === 'nsis' || installerType === 'auto') {
      const header = Buffer.alloc(Math.min(size, 1024 * 1024))
      await handle.read(header, 0, header.length, 0)
      const marker = Buffer.concat([
        Buffer.from([0xef, 0xbe, 0xad, 0xde]),
        Buffer.from('NullsoftInst'),
      ])
      if (header.indexOf(marker, offset + pe.length) !== -1)
        detectedType = 'nsis'
      assert(
        installerType !== 'nsis' || detectedType === 'nsis',
        'Expected an NSIS installer.',
      )
    }
    if (detectedType === 'exe') {
      assert(
        machine === machines[architecture],
        'Executable architecture does not match release metadata.',
      )
    }
  } finally {
    await handle.close()
  }
  const facts = await fileFacts(path, size)
  return installerType === 'auto'
    ? { ...facts, installerType: detectedType }
    : facts
}

async function fileFacts(path, size) {
  const hash = createHash('sha256')
  for await (const chunk of createReadStream(path)) hash.update(chunk)
  return { fileSize: size, sha256: hash.digest('hex') }
}

export async function readManifest(path = manifestPath) {
  return validateManifest(JSON.parse(await readFile(path, 'utf8')))
}

function isReleaseMetadata(name) {
  const parts = name.split('/')
  const [platform, version, architecture, file] = parts
  return (
    name === 'README.txt' ||
    (parts.length === 2 &&
      version === 'README.txt' &&
      Object.hasOwn(platformTypes, platform)) ||
    (parts.length === 4 &&
      file === 'release.json' &&
      validTarget(platform, version, architecture))
  )
}

async function listLocalFiles(directory) {
  const entries = await readdir(directory, {
    recursive: true,
    withFileTypes: true,
  })
  return entries.flatMap((entry) => {
    if (entry.isDirectory()) return []
    const path = relative(directory, resolve(entry.parentPath, entry.name))
      .split(sep)
      .join('/')
    assert(entry.isFile(), `Unexpected entry under public/downloads: ${path}.`)
    return [path]
  })
}

async function inspectInstaller(path, { installerType, architecture }) {
  if (installerType === 'nsis' || installerType === 'exe') {
    return inspectExecutable(path, architecture, installerType)
  }
  return fileFacts(path, (await stat(path)).size)
}

export async function loadReleases(
  manifest = manifestPath,
  directory = downloadDirectory,
) {
  const releases = await readManifest(manifest)
  const registered = new Map(
    releases.map((release) => [release.downloadUrl, release]),
  )
  const available = new Set(await listLocalFiles(directory))
  for (const name of available) {
    if (isReleaseMetadata(name)) continue
    const downloadUrl = `/downloads/${name}`
    const explicit = registered.get(downloadUrl)
    if (explicit) {
      const facts = await inspectInstaller(resolve(directory, name), explicit)
      assert(
        facts.fileSize === explicit.fileSize &&
          facts.sha256 === explicit.sha256,
        `Size or checksum mismatch for ${name}.`,
      )
      continue
    }
    const [platform, version, architecture, file] = name.split('/')
    assert(
      !!file &&
        name.split('/').length === 4 &&
        validTarget(platform, version, architecture) &&
        safeName.test(file) &&
        !file.includes('..'),
      `Unregistered file under public/downloads: ${name}. Use <platform>/<version>/<architecture>/<file>.`,
    )
    const type = Object.entries(platformTypes[platform]).find(([, extension]) =>
      file.toLowerCase().endsWith(extension),
    )?.[0]
    assert(type, `Unsupported installer extension for ${platform}: ${file}.`)
    const metadataName = posix.join(
      platform,
      version,
      architecture,
      'release.json',
    )
    const metadata = available.has(metadataName)
      ? JSON.parse(await readFile(resolve(directory, metadataName), 'utf8'))
      : {}
    assert(
      metadata && typeof metadata === 'object' && !Array.isArray(metadata),
      `Invalid release metadata: ${metadataName}.`,
    )
    const installerType =
      type === 'exe' ? (metadata.installerType ?? 'auto') : type
    assert(
      type !== 'exe' || ['auto', 'nsis', 'exe'].includes(installerType),
      `Invalid Windows EXE installer type: ${name}.`,
    )
    const path = resolve(directory, name)
    const facts =
      installerType === 'auto'
        ? await inspectExecutable(path, architecture, 'auto')
        : await inspectInstaller(path, { installerType, architecture })
    releases.push({
      platform,
      version,
      architecture,
      downloadUrl,
      installerType: facts.installerType ?? installerType,
      channel: metadata.channel ?? 'preview',
      publishedAt: metadata.publishedAt,
      releaseNotes: metadata.releaseNotes,
      signed: metadata.signed,
      ...facts,
    })
  }
  for (const release of registered.values()) {
    if (release.downloadUrl.startsWith('/downloads/')) {
      assert(
        available.has(release.downloadUrl.slice('/downloads/'.length)),
        `Missing installer: ${release.downloadUrl}.`,
      )
    }
  }
  return validateManifest(releases)
}
