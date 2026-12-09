import { test } from 'node:test'
import assert from 'node:assert/strict'
import { mkdtemp, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import {
  checkLocalFiles,
  inspectExecutable,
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
  const path = join(dir, 'setup.exe')
  try {
    const file = Buffer.alloc(200)
    file.write('MZ', 0)
    file.writeUInt32LE(64, 60)
    file.writeUInt32LE(0x4550, 64)
    file.writeUInt16LE(0x8664, 68)
    file.writeUInt16LE(2, 86)
    await writeFile(path, file)
    const facts = await inspectExecutable(path, 'x64')
    await checkLocalFiles([{ ...fixture, ...facts }], dir)
    await assert.rejects(inspectExecutable(path, 'arm64'), /architecture/)
    await assert.rejects(inspectExecutable(path, 'x64', 'nsis'), /NSIS/)
    await assert.rejects(checkLocalFiles([], dir), /Unregistered/)
    file.writeUInt16LE(0x14c, 68)
    file.writeUInt32LE(0xdeadbeef, 100)
    file.write('NullsoftInst', 104)
    await writeFile(path, file)
    await assert.rejects(
      checkLocalFiles([{ ...fixture, ...facts }], dir),
      /architecture/,
    )
    await inspectExecutable(path, 'x64', 'nsis')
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
