import { test } from 'node:test'
import assert from 'node:assert/strict'
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import {
  inspectExecutable,
  loadReleases,
  validateManifest,
} from '../scripts/releases.mjs'
import { getSiteSettings } from '../scripts/site-settings.mjs'

const fixture = {
  version: '1.0.0',
  publishedAt: '2026-12-01',
  channel: 'stable',
  architecture: 'x64',
  platform: 'windows',
  installerType: 'exe',
  downloadUrl: '/downloads/setup.exe',
  fileSize: 200,
  sha256: 'a'.repeat(64),
  releaseNotes: { en: 'Verified release', vi: 'Bản phát hành đã xác minh' },
  signed: false,
}

test('validates release identity, dates, bilingual notes and installer URLs', () => {
  assert.equal(validateManifest([fixture]).length, 1)
  for (const change of [
    { version: '1.0.0-beta.1' },
    { publishedAt: '2026-02-30' },
    { downloadUrl: '/downloads/../setup.exe' },
    { downloadUrl: 'javascript:alert(1)' },
    { downloadUrl: 'https://user@example.com/setup.exe' },
    { releaseNotes: { en: 'English' } },
  ])
    assert.throws(() => validateManifest([{ ...fixture, ...change }]))
  assert.throws(() => validateManifest([fixture, fixture]))
})

test('checks PE headers, handles an x86 NSIS stub and rejects unregistered executables', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'aura-release-'))
  const downloads = join(dir, 'downloads')
  const path = join(downloads, 'setup.exe')
  const manifest = join(dir, 'releases.json')
  try {
    await mkdir(downloads)
    const file = Buffer.alloc(200)
    file.write('MZ', 0)
    file.writeUInt32LE(64, 60)
    file.writeUInt32LE(0x4550, 64)
    file.writeUInt16LE(0x8664, 68)
    file.writeUInt16LE(2, 86)
    await writeFile(path, file)
    const facts = await inspectExecutable(path, 'x64')
    await writeFile(manifest, JSON.stringify([{ ...fixture, ...facts }]))
    assert.equal((await loadReleases(manifest, downloads)).length, 1)
    await assert.rejects(inspectExecutable(path, 'arm64'), /architecture/)
    await assert.rejects(inspectExecutable(path, 'x64', 'nsis'), /NSIS/)
    await writeFile(manifest, '[]')
    await assert.rejects(loadReleases(manifest, downloads), /Unregistered/)
    file.writeUInt16LE(0x14c, 68)
    file.writeUInt32LE(0xdeadbeef, 100)
    file.write('NullsoftInst', 104)
    await writeFile(path, file)
    await writeFile(manifest, JSON.stringify([{ ...fixture, ...facts }]))
    await assert.rejects(loadReleases(manifest, downloads), /architecture/)
    await inspectExecutable(path, 'x64', 'nsis')
  } finally {
    await rm(dir, { recursive: true, force: true })
  }
})

test('discovers version folders, hashes dropped packages and retains older releases', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'aura-release-'))
  const downloads = join(dir, 'downloads')
  const manifest = join(dir, 'releases.json')
  try {
    await writeFile(manifest, '[]')
    for (const [platform, version, architecture, name] of [
      ['linux', '2.0.0', 'x64', 'AuraWallpaper.AppImage'],
      ['linux', '1.0.0', 'x64', 'AuraWallpaper.AppImage'],
      ['macos', '2.0.0', 'universal', 'AuraWallpaper.dmg'],
      ['windows', '1.0.0', 'x64', 'AuraWallpaper_1.0.0_x64.zip'],
    ]) {
      const path = join(downloads, platform, version, architecture)
      await mkdir(path, { recursive: true })
      await writeFile(join(path, name), Buffer.from('test fixture'))
    }
    const releases = await loadReleases(manifest, downloads)
    assert.equal(releases.length, 4)
    const windows = releases.find((item) => item.platform === 'windows')
    assert.equal(windows.installerType, 'zip')
    assert.equal(
      windows.downloadUrl,
      '/downloads/windows/1.0.0/x64/AuraWallpaper_1.0.0_x64.zip',
    )
    const mac = releases.find((item) => item.platform === 'macos')
    assert.equal(
      mac.downloadUrl,
      '/downloads/macos/2.0.0/universal/AuraWallpaper.dmg',
    )
    assert.equal(mac.fileSize, 12)
    assert.match(mac.sha256, /^[a-f0-9]{64}$/)
    assert.equal(mac.channel, 'preview')
    assert.equal(mac.publishedAt, undefined)
    assert.equal(mac.signed, undefined)
    await writeFile(
      join(downloads, 'macos/2.0.0/universal/unsupported.exe'),
      'invalid package',
    )
    await assert.rejects(
      loadReleases(manifest, downloads),
      /Unsupported installer extension/,
    )
  } finally {
    await rm(dir, { recursive: true, force: true })
  }
})

test('requires an HTTPS origin for indexable output and disallows conflicting subpaths', () => {
  assert.throws(() => getSiteSettings({ SITE_INDEXABLE: 'true' }), /SITE_URL/)
  assert.throws(() =>
    getSiteSettings({ SITE_URL: 'https://example.com/docs/' }),
  )
  assert.throws(() => getSiteSettings({ SITE_BASE: '//example.com' }))
  const settings = getSiteSettings({
    SITE_URL: 'https://example.com',
    SITE_BASE: '/aura/',
    SITE_INDEXABLE: 'true',
  })
  assert.equal(settings.base, '/aura/')
  assert.equal(settings.indexable, true)
})
