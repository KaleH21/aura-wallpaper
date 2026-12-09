# AuraWallpaper official website

Astro static pages and bilingual guides for AuraWallpaper Desktop. Run commands in `website/` with Node 24 and pnpm 11.22.0. Use `pnpm.cmd` on Windows if PowerShell blocks the shim.

```sh
pnpm install
pnpm dev
pnpm lint
pnpm format:check
pnpm typecheck
pnpm build
pnpm links
pnpm exec playwright install
pnpm test
pnpm lighthouse
pnpm preview
```

The build writes `dist/` and prepares the Pagefind index. Production serves static files. Populate `.env` from `.env.example` or set the same variables in your host. See [deployment](docs/DEPLOYMENT.md), [current verification](docs/TESTING.md) and [roadmap](docs/ROADMAP.md).

## Add a downloadable build

The desktop `scripts/build.ps1` writes the Windows x64 ZIP here with its setup executable in `app/`. Copy other approved builds to `public/downloads/<platform>/<version>/<architecture>/` and run `pnpm build`. The build calculates size and SHA-256 and lists new and previous versions automatically. Restart the dev server after adding a file if you are previewing locally. For a Git-connected Vercel deployment, commit and push the download asset with the website changes.

```text
public/downloads/
  windows/1.0.0/x64/AuraWallpaper_1.0.0_x64.zip
  macos/<version>/<architecture>/<installer>
  linux/<version>/<architecture>/<installer>
```

| Platform  | Architectures               | Formats                    |
| --------- | --------------------------- | -------------------------- |
| `windows` | `x64`, `x86`, `arm64`       | EXE, MSI, ZIP              |
| `macos`   | `x64`, `arm64`, `universal` | DMG, PKG, ZIP              |
| `linux`   | `x64`, `x86`, `arm64`       | AppImage, DEB, RPM, TAR.GZ |

Drop-only packages appear as previews. An optional `release.json` beside the installer can set `channel`, `publishedAt` (YYYY-MM-DD), bilingual `releaseNotes`, `signed` and the Windows EXE `installerType`. The included [Windows preview metadata](public/downloads/windows/0.1.0/x64/release.json) is an example. Only set signing and release claims after verifying them for every package that shares that metadata file.

## Prepare Windows metadata or link an external installer

1. Build the Windows installer and verify that this exact file is approved for public redistribution. Confirm Windows architecture, signing status and bilingual release notes. Authenticode status can be checked in PowerShell with `Get-AuthenticodeSignature -LiteralPath <installer.exe>`.
2. Open `/release-prep/` in a local preview or on HTTPS. Select the EXE, enter the release details and export the JSON. The tool reads the EXE locally and calculates its SHA-256.
3. For external hosting, upload the approved EXE to your release asset host (for example, a public GitHub Release). Enter its direct public HTTPS EXE link in the tool. To serve the EXE with the website, leave the URL field blank.
4. In `website/`, run the command below. It verifies metadata, the PE header and the file hash, registers the release, then copies the EXE to `public/downloads/` for local hosting. For NSIS, validate the bundled payload architecture from the Windows build target because the installer stub can itself be x86.

```sh
pnpm release:add --installer "path/to/AuraWallpaper-setup.exe" --metadata "path/to/aurawallpaper-1.2.3-x64.json"
```

The release CLI uses Node built-ins. To run it without installing the website dependencies first, replace `pnpm release:add` with `node scripts/add-release.mjs`.

The CLI can also create the metadata directly:

```sh
pnpm release:add --installer "path/to/AuraWallpaper-setup.exe" --version 1.2.3 --date YYYY-MM-DD --channel stable --arch x64 --type nsis --notes-en release-en.txt --notes-vi release-vi.txt
```

Use `--signed` only after verifying Authenticode. Use `--url https://…/AuraWallpaper-setup.exe` to register an externally hosted file. Check that the external asset matches the original EXE. The build validates local assets directly and can build without reaching an upstream release API.

Explicit entries in `src/data/releases.json` remain supported for external links and earlier registrations. Use an external asset when the installer exceeds your Git or static hosting limits.

## Edit content and branding

- Edit marketing copy in `src/i18n/marketing.ts` and reusable components in `src/components/`.
- Add a Markdown file to each language under `src/content/docs/` or `src/content/blog/`. Use the same slug across languages and a unique guide order. The collection schema requires title, description, language, slug and updated date.
- Add genuine captures as WebP in `src/assets/screenshots/`, using the guide slug for each file. The homepage uses `wallpaper-library.webp`. Update the asset inventory after every capture. Add social cards to `public/social/`.
- Update verified benchmarks on the performance page and in [the report](docs/PERFORMANCE.md). Include the machine, OS, build, media and protocol. Web metric results belong in the same report as a separate measurement.
- Update approved brand tokens in `src/styles/tokens.css` and the app icon in `public/icon.png`. Record the source of any change in [BRAND_ANALYSIS](docs/BRAND_ANALYSIS.md).
