import assert from 'node:assert/strict'
import { readdir, readFile, stat } from 'node:fs/promises'
import { relative, resolve, sep } from 'node:path'
import { gzipSync } from 'node:zlib'
import { parse } from 'parse5'
import { readBuildEnvironment, getSiteSettings } from './site-settings.mjs'

const root = resolve('dist')
const settings = getSiteSettings(readBuildEnvironment())
const base = settings.base.replace(/\/$/, '') + '/'
const origin = settings.site || 'https://aura-output.invalid'
const documents = new Map()

function* elements(node) {
  if (node.tagName) yield node
  for (const child of node.childNodes || []) yield* elements(child)
}

const attr = (node, key) => node?.attrs?.find(({ name }) => name === key)?.value
const text = (node) =>
  (node.nodeName === '#text'
    ? node.value
    : (node.childNodes || []).map(text).join('')
  ).trim()
const normalize = (file) => relative(root, file).replaceAll(sep, '/')

for (const file of await readdir(root, { recursive: true })) {
  if (!file.endsWith('.html')) continue
  const fullPath = resolve(root, file)
  const route =
    base +
    normalize(fullPath)
      .replace(/(?:^|\/)index\.html$/, '/')
      .replace(/^\//, '')
  const html = await readFile(fullPath, 'utf8')
  documents.set(route, { html, tags: [...elements(parse(html))] })
}

assert(documents.has(base), 'Missing homepage.')
assert(documents.has(base + 'vi/'), 'Missing Vietnamese homepage.')
assert(documents.has(base + '404.html'), 'Missing custom 404.')
const titles = new Set()
const failures = []

for (const [route, { tags }] of documents) {
  const label = `[${route}]`
  const title = tags.find((tag) => tag.tagName === 'title')
  assert(title && text(title), `${label} Missing title.`)
  assert(!titles.has(text(title)), `${label} Duplicate title.`)
  titles.add(text(title))
  assert.equal(
    tags.filter((tag) => tag.tagName === 'h1').length,
    1,
    `${label} Expected one H1.`,
  )
  assert(
    tags.some(
      (tag) =>
        tag.tagName === 'meta' &&
        attr(tag, 'name') === 'description' &&
        attr(tag, 'content'),
    ),
    `${label} Missing description.`,
  )
  assert.equal(
    attr(
      tags.find((tag) => tag.tagName === 'html'),
      'lang',
    ),
    route.startsWith(base + 'vi/') ? 'vi' : 'en',
  )
  const privateRoute = /(?:404\.html|release-prep\/)$/u.test(route)
  const indexable = settings.indexable && !privateRoute
  const robots = tags.find(
    (tag) => tag.tagName === 'meta' && attr(tag, 'name') === 'robots',
  )
  assert.equal(
    attr(robots, 'content')?.includes('noindex') ?? false,
    !indexable,
    `${label} Wrong robots state.`,
  )
  if (indexable) {
    const canonical = tags.find(
      (tag) => tag.tagName === 'link' && attr(tag, 'rel') === 'canonical',
    )
    assert.equal(
      attr(canonical, 'href'),
      new URL(route, origin).href,
      `${label} Canonical mismatch.`,
    )
    const english = route.startsWith(base + 'vi/')
      ? base + route.slice((base + 'vi/').length)
      : route
    const vietnamese = base + 'vi/' + english.slice(base.length)
    for (const language of ['en', 'vi', 'x-default']) {
      const alternate = tags.find(
        (tag) =>
          attr(tag, 'rel') === 'alternate' &&
          attr(tag, 'hreflang') === language,
      )
      const expected = language === 'vi' ? vietnamese : english
      assert.equal(
        attr(alternate, 'href'),
        new URL(expected, origin).href,
        `${label} Wrong alternate ${language}.`,
      )
    }
  }
  for (const tag of tags) {
    if (tag.tagName === 'script' && attr(tag, 'type') === 'application/ld+json')
      JSON.parse(text(tag))
    const srcset = attr(tag, 'srcset')
    const preview =
      attr(tag, 'property') === 'og:image' ? attr(tag, 'content') : undefined
    const targets = [
      attr(tag, 'href'),
      attr(tag, 'src'),
      preview,
      ...(srcset
        ? srcset.split(',').map((item) => item.trim().split(/\s+/)[0])
        : []),
    ]
    for (const target of targets) {
      if (!target || target.startsWith('data:')) continue
      const url = new URL(target, new URL(route, origin))
      if (url.origin !== new URL(origin).origin) continue
      if (!url.pathname.startsWith(base)) {
        failures.push(`${label} Outside base: ${target}`)
        continue
      }
      const path = decodeURIComponent(url.pathname)
      const routeInfo = documents.get(path)
      if (routeInfo) {
        if (
          url.hash &&
          !routeInfo.tags.some(
            (node) =>
              attr(node, 'id') === decodeURIComponent(url.hash.slice(1)),
          )
        )
          failures.push(`${label} Missing anchor: ${target}`)
      } else {
        const file = await stat(resolve(root, path.slice(base.length))).catch(
          () => undefined,
        )
        if (!file?.isFile()) failures.push(`${label} Missing target: ${target}`)
      }
    }
  }
}

assert.deepEqual(failures, [], failures.join('\n'))
for (const file of ['robots.txt', 'pagefind/pagefind.js'])
  assert((await stat(resolve(root, file))).isFile())
if (settings.indexable) {
  assert((await stat(resolve(root, 'sitemap.xml'))).isFile())
  for (const filename of (await readdir(root)).filter((name) =>
    /^sitemap-\d+\.xml$/.test(name),
  )) {
    assert(
      !(await readFile(resolve(root, filename), 'utf8')).includes(
        '/release-prep/',
      ),
      'Private utility listed in sitemap.',
    )
  }
}

const homepage = documents.get(base)
const paths = (tag, key) =>
  new Set(
    homepage.tags
      .filter(tag)
      .map((node) => attr(node, key))
      .filter(Boolean),
  )
const scripts = paths((tag) => tag.tagName === 'script', 'src')
const styles = paths(
  (tag) => tag.tagName === 'link' && attr(tag, 'rel') === 'stylesheet',
  'href',
)
async function totalGzip(files) {
  let size = 0
  for (const source of files)
    size += gzipSync(
      await readFile(resolve(root, source.slice(base.length))),
    ).length
  return size
}
const js = await totalGzip(scripts)
const css = await totalGzip(styles)
const html = gzipSync(homepage.html).length
console.log(
  JSON.stringify(
    { routes: documents.size, homepageGzipBytes: { html, js, css } },
    null,
    2,
  ),
)
assert(js < 100 * 1024, 'Homepage JavaScript exceeds 100 KiB gzip.')
assert(css < 50 * 1024, 'Homepage CSS exceeds 50 KiB gzip.')
