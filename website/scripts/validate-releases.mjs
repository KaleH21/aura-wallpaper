import { checkLocalFiles, readManifest } from './releases.mjs'

await checkLocalFiles(await readManifest())
console.log('Release manifest and local installers verified.')
