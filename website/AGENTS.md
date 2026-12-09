# AuraWallpaper website guidelines

Read the repository root AGENTS.md and the website architecture before editing.

## Architecture

- Keep the site static. Use build-time integrations and reusable Astro components. Add React only when a real interaction justifies an island.
- Keep runtime backend services out of the website. Keep Desktop build, dependencies and features isolated.
- Validate release metadata and local files at build time.

## Design, accessibility and performance

- Use the verified AuraWallpaper tokens across responsive layouts and both language versions.
- Prefer static HTML and minimal client JavaScript. Avoid global hydration and unnecessary libraries.
- Optimize assets and honor keyboard operation, visible focus and reduced motion. Maintain the performance budgets and record only measured benchmarks.

## SEO and content

- Include metadata for public content and render meaningful text in generated HTML.
- Keep canonical URLs, hreflang, sitemap, robots and structured data aligned with the deploy origin and base path.
- Verify marketing and documentation against Desktop source and acceptance records.
- Keep English and Vietnamese entries paired. Respect asset terms. Use real release, benchmark and product information.

## Verification

- Run lint, formatting checks, typecheck, tests, accessibility, production build and link validation for milestones.
- Resolve errors and update docs and the roadmap before marking milestones complete.
