# Static deployment

Use Node 24 and pnpm 11.22.0. Treat `website/` as the project root. Build using `pnpm build` and serve `dist/` as files. Set `SITE_URL` to the confirmed HTTPS origin, `SITE_BASE` to the mounting path and `SITE_INDEXABLE=true` on production only. A project subpath is supplied separately from the origin. Use `pnpm links` against the same environment.

| Host             | Settings                                                                                                                                                                                                                                                            |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| GitHub Pages     | Set repository variables WEBSITE_SITE_URL and WEBSITE_SITE_BASE. Use `/repository-name/` for a project site and `/` for an origin-root site. Select GitHub Actions as the Pages source. Run the website workflow with deploy_pages enabled to publish after checks. |
| Cloudflare Pages | Point the root at `website`, use `pnpm build` and select `dist` as output. Use the _headers file generated from `public/`.                                                                                                                                          |
| Netlify          | Set `website` as base. The supplied netlify.toml sets the command, output and headers.                                                                                                                                                                              |
| Vercel           | Set the project's Root Directory to `website`; use its vercel.json static output settings and default Astro project framework.                                                                                                                                      |

Use directory index routing and the generated 404.html. A repo subpath build includes the subpath in local URLs, site metadata and Pagefind asset lookup. On a subpath host, the origin-level robots.txt is addressed separately from the site's own file. Submit the configured sitemap URL through your verified search console if the root robots.txt belongs to another project.

## Vercel setup

Import the repository from GitHub and set **Root Directory** to `website` and **Framework Preset** to Astro. The checked-in `vercel.json` sets the build command to `pnpm build` and the output directory to `dist`.

Enable Corepack with `ENABLE_EXPERIMENTAL_COREPACK=1` in both Preview and Production so Vercel reads the repo’s pnpm version from `package.json`. Keep Install Command on automatic detection. The website pins Node.js 24.x.

Deploy first with `SITE_BASE=/` and the default noindex state. When the stable production domain is ready, supply its HTTPS origin as `SITE_URL` and set `SITE_INDEXABLE=true` in the Production environment, then redeploy. Preview deployments keep the default noindex state. [Vercel build configuration](https://vercel.com/docs/builds/configure-a-build)

Self-hosted downloads are built from `public/downloads/<platform>/<version>/<architecture>/`. Commit the actual package files so the Vercel checkout includes them. The source includes the unsigned Windows 0.1.0 base preview. macOS and Linux show availability only when packages exist. Use a reviewed public HTTPS download URL for externally hosted installers.
