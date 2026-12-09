import { getCollection } from 'astro:content'
import type { Locale } from '../config/site'

export const guides = async (locale: Locale) =>
  (await getCollection('docs', ({ data }) => data.locale === locale)).toSorted(
    (a, b) => a.data.order - b.data.order,
  )
export const articles = async (locale: Locale) =>
  (await getCollection('blog', ({ data }) => data.locale === locale)).toSorted(
    (a, b) => b.data.updated.localeCompare(a.data.updated),
  )
