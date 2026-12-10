# Verification

Run `pnpm lint`, `pnpm format:check`, `pnpm typecheck`, `pnpm build`, `pnpm links`, `pnpm test` and `pnpm lighthouse`. The browser suite reads the static output and covers Chromium, Firefox, WebKit and mobile Chromium. Exercise both the origin root and a project subpath.

## Recorded locally

- The 1.0.3 release pages passed ESLint, Astro Check, the production build and generated links for 63 routes. The local desktop and mobile Edge suite passed 15 cases, including both homepage paths to the feature details, axe accessibility checks and the mobile transfer budget. One desktop case is mobile-only. The four Node release and configuration tests also passed.
- GitHub Actions passed the website suite and Lighthouse after pinning the runner to Ubuntu 24.04. Local Lighthouse completed on four routes, with SEO warnings for the default non-indexable local origin.

- The 1.0.2 release metadata passed Prettier, ESLint, Astro Check, the production build, link validation, four Node tests and 13 Chromium desktop and mobile tests. The public Windows ZIP matched the SHA-256 listed on the download page.

- The 1.0.1 public-version regression check covered downloads, changelogs and documentation in English and Vietnamese. Desktop and mobile Chromium passed 13 tests, with one desktop case reserved for mobile. Four Node tests, ESLint, Astro Check, the static build and production-origin link validation also passed. Prettier passed for the updated TypeScript files. The repository-wide check lists existing Windows line-ending differences and Astro formatting warnings.

- The Windows ZIP changes passed ESLint, Astro Check, the four release tests, the static build and generated-link validation. Eleven desktop and mobile Chromium checks passed against the built site using the available Chromium binary. The desktop run skipped the mobile-only transfer-budget check. Both download pages displayed the SHA-256 of the 77,064,142-byte Windows ZIP, and the copy in the static output matched the source asset.

- The Node manifest and site configuration tests passed.
- The empty public release manifest and downloads directory passed build-time validation.
- The real local base NSIS package was verified at 3,422,008 bytes with SHA-256 `9048bcd389b1f421a0a7def07694c423388c2b5d1f73dd3ff81933c06499fe49`, matching the Desktop acceptance report. Its stub is x86. Public release metadata was left empty.
- Desktop ESLint, TypeScript, both Vitest tests and a Vite production build in a separate output directory passed after scoping Desktop tooling to its own files.
- The release CLI was exercised in an isolated copy with the real NSIS base installer. Local staging, duplicate rejection, checksum revalidation and JSON import passed.
- All 34 editorial entries passed front matter and language-pair validation. TypeScript blocks parsed and the workflow passed YAML parsing. The cached Prettier passed on JS, TS, styles, Markdown, YAML, and JSON.
- The Vercel readiness check used Node.js 24 and pnpm 11.22.0. ESLint and Astro Check passed. The root-path build and generated HTML link audit covered 61 routes. Pagefind indexed 32 guides in two languages. The production origin used for this local check was a reserved test domain.
- Local Chrome checks passed for Vietnamese search with and without diacritics, keyboard navigation and gallery controls, JavaScript-free documentation, the custom 404, inactive download state, theme persistence, responsive widths and homepage axe checks. Playwright's pinned Chromium binary, Firefox, WebKit, mobile transfer and Lighthouse were not verified.
- Versioned downloads passed the release unit tests, ESLint, and Astro Check. Static builds and link audits passed at `/` and at a repository subpath. The English and Vietnamese download pages both served the 3,422,008-byte Windows 0.1.0 base installer over HTTP with the expected SHA-256. macOS and Linux discovery were tested with fixtures; no packages for either were published.
- The icon and motion changes passed ESLint, Astro Check, the static build and its 61-route output check. The browser suite passed 11 cases in installed Chrome using desktop and mobile settings. The mobile-only transfer test was skipped in the desktop project. An additional touch check verified outside dismissal and language navigation from the Vietnamese documentation index to its English counterpart.
- The refreshed Windows 0.1.0 base installer contains the desktop build with the startup logo and updated layouts. The NSIS payload matched the built executable and contains no bundled media tools. The staged installer and static output both measured 3,442,803 bytes with SHA-256 `a8036c10dc5de4a15a3ab4fa597af70320bc7ca6ca448e3bdb38214580cb2128`. Both generated download pages list that checksum. The release validator, four Node tests, ESLint, Astro Check, root build, and link audit passed locally.
