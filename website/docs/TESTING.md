# Verification

Run `pnpm lint`, `pnpm format:check`, `pnpm typecheck`, `pnpm build`, `pnpm links`, `pnpm test` and `pnpm lighthouse`. The browser suite reads the static output and covers Chromium, Firefox, WebKit and mobile Chromium. Exercise both the origin root and a project subpath.

## Recorded locally

- The Node manifest and site configuration tests passed.
- The empty public release manifest and downloads directory passed build-time validation.
- The real local base NSIS package was verified at 3,422,008 bytes with SHA-256 `9048bcd389b1f421a0a7def07694c423388c2b5d1f73dd3ff81933c06499fe49`, matching the Desktop acceptance report. Its stub is x86. Public release metadata was left empty.
- Desktop ESLint, TypeScript, both Vitest tests and a Vite production build in a separate output directory passed after scoping Desktop tooling to its own files.
- The release CLI was exercised in an isolated copy with the real NSIS base installer. Local staging, duplicate rejection, checksum revalidation and JSON import passed.
- All 34 editorial entries passed front matter and language-pair validation. TypeScript blocks parsed and the workflow passed YAML parsing. The cached Prettier passed on JS, TS, styles, Markdown, YAML, and JSON. Astro formatting and typechecking remain pending.
- Astro installation and its production/build-dependent checks are blocked by npm registry access errors. No browser, axe, Pagefind or Lighthouse result is claimed.
