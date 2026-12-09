import type { APIRoute } from 'astro'
import { asset } from '../config/site'

export const prerender = true
export const GET: APIRoute = ({ site }) => {
  const sitemap =
    site && __SITE_INDEXABLE__
      ? `Sitemap: ${new URL(asset('sitemap.xml'), site)}\n`
      : ''
  return new Response(`User-agent: *\nAllow: /\n${sitemap}`, {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  })
}
