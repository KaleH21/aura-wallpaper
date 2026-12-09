import { randomUUID } from 'node:crypto'
import { constants } from 'node:fs'
import {
  copyFile,
  mkdir,
  open,
  readFile,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises'
import { basename, dirname, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import {
  downloadDirectory,
  inspectExecutable,
  loadReleases,
  manifestPath,
  readManifest,
  safeExecutableName,
  validateManifest,
} from './releases.mjs'

const { values } = parseArgs({
  options: {
    installer: { type: 'string' },
    metadata: { type: 'string' },
    version: { type: 'string' },
    date: { type: 'string' },
    channel: { type: 'string', default: 'preview' },
    arch: { type: 'string', default: 'x64' },
    type: { type: 'string', default: 'nsis' },
    'notes-en': { type: 'string' },
    'notes-vi': { type: 'string' },
    url: { type: 'string' },
    signed: { type: 'boolean', default: false },
  },
})

async function addRelease() {
  if (
    !values.installer ||
    (!values.metadata &&
      (!values.version ||
        !values.date ||
        !values['notes-en'] ||
        !values['notes-vi']))
  ) {
    throw new Error(
      'Required: --installer FILE.exe and either --metadata FILE.json or --version VERSION --date YYYY-MM-DD --notes-en FILE --notes-vi FILE',
    )
  }
  const name = basename(values.installer)
  if (!safeExecutableName.test(name))
    throw new Error('Use a plain Windows .exe filename.')
  let destination
  const temporary = `${manifestPath}.${randomUUID()}.tmp`
  const lockPath = `${manifestPath}.lock`
  const lock = await open(lockPath, 'wx')
  let copied = false
  try {
    const releases = await readManifest()
    const supplied = values.metadata
      ? validateManifest([
          JSON.parse(await readFile(values.metadata, 'utf8')),
        ])[0]
      : undefined
    const binary = await inspectExecutable(
      values.installer,
      supplied?.architecture ?? values.arch,
      supplied?.installerType ?? values.type,
    )
    if (
      supplied &&
      (supplied.sha256 !== binary.sha256 ||
        supplied.fileSize !== binary.fileSize)
    ) {
      throw new Error(
        'The selected installer does not match the exported metadata.',
      )
    }
    const release = supplied ?? {
      version: values.version,
      publishedAt: values.date,
      channel: values.channel,
      architecture: values.arch,
      platform: 'windows',
      installerType: values.type,
      downloadUrl:
        values.url ??
        `/downloads/windows/${values.version}/${values.arch}/${name}`,
      ...binary,
      releaseNotes: {
        en: (await readFile(values['notes-en'], 'utf8')).trim(),
        vi: (await readFile(values['notes-vi'], 'utf8')).trim(),
      },
      signed: values.signed,
    }
    const next = validateManifest([release, ...releases])
    await writeFile(temporary, JSON.stringify(next, null, 2) + '\n', {
      flag: 'wx',
    })
    if (release.downloadUrl.startsWith('/downloads/')) {
      if (release.downloadUrl.split('/').at(-1) !== name)
        throw new Error('Use the original filename for local hosting.')
      destination = resolve(
        downloadDirectory,
        release.downloadUrl.slice('/downloads/'.length),
      )
      await mkdir(dirname(destination), { recursive: true })
      await copyFile(values.installer, destination, constants.COPYFILE_EXCL)
      copied = true
    }
    await loadReleases(temporary)
    await rename(temporary, manifestPath)
    copied = false
    console.log(
      `Added ${release.version} (${release.channel}) to the local manifest.`,
    )
  } finally {
    await lock.close()
    await Promise.all([
      unlink(lockPath),
      unlink(temporary).catch((error) => {
        if (error.code !== 'ENOENT') throw error
      }),
      copied ? unlink(destination) : undefined,
    ])
  }
}

try {
  await addRelease()
} catch (error) {
  console.error(error instanceof Error ? error.message : error)
  process.exitCode = 1
}
