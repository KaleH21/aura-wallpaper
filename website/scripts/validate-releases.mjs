import { loadReleases } from './releases.mjs'

const releases = await loadReleases()
console.log(`${releases.length} release asset(s) verified.`)
