import { createReadStream } from 'node:fs'
import { stat } from 'node:fs/promises'
import { createServer } from 'node:http'
import { extname, resolve, sep } from 'node:path'
import { getSiteSettings, readBuildEnvironment } from './site-settings.mjs'

const root = resolve('dist')
const base =
  getSiteSettings(readBuildEnvironment()).base.replace(/\/$/, '') + '/'
const port = Number(process.env.WEBSITE_TEST_PORT || 4322)
const mime = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.json': 'application/json',
  '.xml': 'application/xml',
  '.png': 'image/png',
  '.avif': 'image/avif',
  '.webp': 'image/webp',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
}

const server = createServer(async (request, response) => {
  try {
    const path = decodeURIComponent(
      new URL(request.url, 'http://localhost').pathname,
    )
    if (!path.startsWith(base) || path.includes('\\'))
      throw new Error('Path unavailable')
    let file = resolve(root, path.slice(base.length))
    if (file !== root && !file.startsWith(root + sep))
      throw new Error('Path unavailable')
    if ((await stat(file)).isDirectory()) file = resolve(file, 'index.html')
    const details = await stat(file)
    if (!details.isFile()) throw new Error('Path unavailable')
    response.writeHead(200, {
      'Content-Type': mime[extname(file)] || 'application/octet-stream',
      'Content-Length': details.size,
    })
    if (request.method === 'HEAD') return response.end()
    createReadStream(file)
      .on('error', () => response.destroy())
      .pipe(response)
  } catch {
    response.writeHead(404, { 'Content-Type': mime['.html'] })
    if (request.method === 'HEAD') return response.end()
    createReadStream(resolve(root, '404.html'))
      .on('error', () => response.end('Not found'))
      .pipe(response)
  }
})
server.listen(port, '127.0.0.1', () =>
  console.log(`Static preview: http://127.0.0.1:${port}${base}`),
)
