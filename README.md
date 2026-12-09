# AuraWallpaper

Beautiful desktop. Minimal resources.

AuraWallpaper is a Windows 10/11 x64 desktop wallpaper manager built with Tauri, Rust and React. The desktop core works with local files and SQLite. See [the acceptance report](docs/ACCEPTANCE.md) for the current verification status.

## Develop on Windows

Install Node.js LTS, pnpm, x64 MSVC Rust with rustfmt and clippy, Visual Studio Build Tools with the Desktop development with C++ workload and Windows SDK, and the Microsoft Edge WebView2 Runtime. Configure the tools as described in [Build](docs/BUILD.md).

```powershell
pnpm install
pnpm tauri dev
pnpm lint
pnpm typecheck
pnpm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
./scripts/build.ps1
```

On PowerShell installations that restrict script shims, use `pnpm.cmd`. Run the scripts in `scripts/` for environment validation, tests and packaging.

## Use the app

Import media with the toolbar or drop local files onto the management window. Open a wallpaper's details to choose a display and scaling mode. Use the heart button to save a favorite and use Performance to control live playback. Close the main window to leave the tray running. Use Exit in the tray menu to release player resources.

The Windows release build packages MPV, FFmpeg and FFprobe in the NSIS installer and writes the download ZIP to `website/public/downloads/windows/<version>/x64/`. Review [media dependencies and redistribution](THIRD_PARTY_NOTICES.md) before distributing a build, and see [Troubleshooting](docs/TROUBLESHOOTING.md) for startup or playback errors.

## Official website

The static product website and bilingual guides live in [website/](website/README.md). The website owns its dependencies, build, deployment and installer release manifest.
