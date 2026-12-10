# Website architecture

The Desktop app remains a separate Tauri project at the repository root. The website has its own pnpm project, dependencies and static output. Its Astro route enumerator prerenders both languages from the marketing data and Markdown content collections. BaseLayout centralizes navigation, theme entry and metadata. Product components use CSS and small native scripts. Pagefind generates an index in the build and loads on documentation search only.

The shared language icon links directly to the matching static route. The theme icon opens a native disclosure with radio controls. The early theme script restores the saved setting before first paint. Homepage motion uses CSS for short transitions when opening menus and switching product tabs.

The bilingual homepage release section links to the static What’s New page. Both reuse the same feature descriptions. Download availability and package integrity remain tied to validated release metadata.

The static build discovers installers under `public/downloads/<platform>/<version>/<architecture>/`, reads optional release notes and computes package size and SHA-256. The same loader verifies explicit local manifest entries and incorporates external URLs. The browser release utility and Node CLI remain available for explicit Windows registrations. There is no runtime server or storage requirement.

The Desktop packaging script puts the Windows download ZIP in the versioned directory. The ZIP contains the setup executable under `app/`. The site renders the release and its checksum when the archive is present.

The public download and changelog pages show releases starting at 1.0.0. Guides keep their content and hide version badges below 1.0.0. Older packages remain available by their existing direct URLs.

The site's domain and path are build configuration. Crawlable production output requires an approved HTTPS origin and explicit indexable mode. Astro's CSP metadata applies on any static host and allows the WebAssembly used by Pagefind. Header examples add framing and content-type checks on supported hosts.
