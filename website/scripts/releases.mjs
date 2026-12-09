import { createHash } from 'node:crypto'
import { createReadStream } from 'node:fs'
import { open, readFile, readdir, stat } from 'node:fs/promises'
import { resolve } from 'node:path'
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

function assert(condition, message) {
  if (!condition) throw new Error(message)
}

export const releaseKey = ({ version, architecture, installerType }) =>
  `${version}/${architecture}/${installerType}`

export function validateManifest(releases) {
  assert(Array.isArray(releases), 'Expected a release array.')
  const keys = new Set()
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
      typeof publishedAt === 'string' &&
        /^\d{4}-\d{2}-\d{2}$/.test(publishedAt) &&
        Number.isFinite(Date.parse(publishedAt)) &&
        new Date(publishedAt).toISOString().startsWith(publishedAt),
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
      platform === 'windows' && Object.hasOwn(machines, architecture),
      'Invalid Windows architecture.',
    )
    assert(['nsis', 'exe'].includes(installerType), 'Invalid installer type.')
    assert(
      typeof signed === 'boolean' &&
        Number.isSafeInteger(fileSize) &&
        fileSize > 0 &&
        typeof sha256 === 'string' &&
        /^[a-f0-9]{64}$/.test(sha256),
      'Invalid installer signature status, size, or checksum.',
    )
    assert(
      ['en', 'vi'].every(
        (locale) =>
          typeof releaseNotes?.[locale] === 'string' &&
          releaseNotes[locale].trim().length > 0 &&
          releaseNotes[locale].length <= 4000,
      ),
      'Provide concise English and Vietnamese release notes.',
    )
    assert(
      typeof downloadUrl === 'string' && isSafeUrl(downloadUrl),
      'Installer URL must be a local /downloads/ filename or a public HTTPS EXE URL.',
    )
    assert(
      !keys.has(releaseKey(release)) && !urls.has(downloadUrl.toLowerCase()),
      'Duplicate release identity or installer URL.',
    )
    keys.add(releaseKey(release))
    urls.add(downloadUrl.toLowerCase())
  }
  return releases
}

function isSafeUrl(value) {
  if (value.startsWith('/downloads/')) {
    const name = value.slice('/downloads/'.length)
    return safeExecutableName.test(name) && !name.includes('..')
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
      /\.exe$/i.test(url.pathname) &&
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
    if (installerType === 'nsis') {
      const header = Buffer.alloc(Math.min(size, 1024 * 1024))
      await handle.read(header, 0, header.length, 0)
      const marker = Buffer.concat([
        Buffer.from([0xef, 0xbe, 0xad, 0xde]),
        Buffer.from('NullsoftInst'),
      ])
      assert(
        header.indexOf(marker, offset + pe.length) !== -1,
        'Expected an NSIS installer.',
      )
    } else {
      assert(
        machine === machines[architecture],
        'Executable architecture does not match release metadata.',
      )
    }
  } finally {
    await handle.close()
  }
  const hash = createHash('sha256')
  for await (const chunk of createReadStream(path)) hash.update(chunk)
  return { fileSize: size, sha256: hash.digest('hex') }
}

export async function readManifest(path = manifestPath) {
  return validateManifest(JSON.parse(await readFile(path, 'utf8')))
}

export async function checkLocalFiles(releases, directory = downloadDirectory) {
  const registered = new Set()
  for (const release of releases) {
    if (!release.downloadUrl.startsWith('/downloads/')) continue
    const name = release.downloadUrl.slice('/downloads/'.length)
    const binary = await inspectExecutable(
      resolve(directory, name),
      release.architecture,
      release.installerType,
    )
    assert(
      binary.fileSize === release.fileSize && binary.sha256 === release.sha256,
      `Size or checksum mismatch for ${name}.`,
    )
    registered.add(name)
  }
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    assert(
      entry.isFile() &&
        (entry.name === 'README.txt' || registered.has(entry.name)),
      `Unregistered file under public/downloads: ${entry.name}.`,
    )
  }
}
