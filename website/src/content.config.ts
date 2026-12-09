import { defineCollection } from 'astro:content'
import { glob } from 'astro/loaders'
import { z } from 'astro/zod'

const editorial = z.object({
  title: z.string().min(5),
  description: z.string().min(20),
  locale: z.enum(['en', 'vi']),
  slug: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
  updated: z.iso.date(),
})

const docs = defineCollection({
  loader: glob({
    pattern: '**/*.md',
    base: './src/content/docs',
    generateId: ({ entry }) => entry.replaceAll('\\', '/').replace(/\.md$/, ''),
  }),
  schema: editorial.extend({
    order: z.number().int().positive(),
    group: z.enum(['start', 'wallpaper', 'performance', 'manage']),
    version: z.string(),
    status: z.enum(['available', 'experimental', 'planned']),
  }),
})

const blog = defineCollection({
  loader: glob({
    pattern: '**/*.md',
    base: './src/content/blog',
    generateId: ({ entry }) => entry.replaceAll('\\', '/').replace(/\.md$/, ''),
  }),
  schema: editorial,
})

export const collections = { docs, blog }
