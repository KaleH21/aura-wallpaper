# Website architecture

The Desktop app remains a separate Tauri project at the repository root. The website has its own pnpm project, dependencies and static output. Its Astro route enumerator prerenders both languages from the marketing data and Markdown content collections. BaseLayout centralizes navigation, theme entry and metadata. Product components use CSS and small native scripts. Pagefind generates an index in the build and loads on documentation search only.

Release preparation is a local browser utility with a build-time Node CLI. The CLI validates the metadata and local Windows file, then updates the manifest under a lock. The build checks local file hashes again and rejects unregistered files under the public downloads path. External installer URLs are intentionally independent of the site build. There is no runtime server or storage requirement.

The site's domain and path are build configuration. Crawlable production output requires an approved HTTPS origin and explicit indexable mode. Astro's CSP metadata applies on any static host and allows the WebAssembly used by Pagefind. Header examples add framing and content-type checks on supported hosts.
