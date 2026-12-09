# Decisions

- Keep the website in this repository under website, with an independent pnpm project and no Desktop code sharing beyond approved brand assets and verified content.
- Use Astro and browser platform controls for existing interactions. Reserve React islands for a future interaction that requires them.
- Keep release assets in a maintainer-controlled static workflow. File selection generates metadata locally. Deployment is the persistence step.
- Default to noindex when a real production origin has not been established.
- Attach the verified unsigned 0.1.0 Windows base preview at the maintainer's request. Keep media bundles pending redistribution review. Discover future local files by platform, version and architecture at build time. Use no-download states for platforms with no packages.
