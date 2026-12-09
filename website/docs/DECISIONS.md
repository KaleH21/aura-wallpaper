# Decisions

- Keep the website in this repository under website, with an independent pnpm project and no Desktop code sharing beyond approved brand assets and verified content.
- Use Astro and browser platform controls for existing interactions. Reserve React islands for a future interaction that requires them.
- Keep release assets in a maintainer-controlled static workflow. File selection generates metadata locally. Deployment is the persistence step.
- Default to noindex when a real production origin has not been established.
- Keep the public release manifest empty while the 0.1.0 packages remain internal. Allow placement of genuine native captures without substituting fabricated product imagery.
