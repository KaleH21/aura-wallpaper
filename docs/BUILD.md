# Windows Build

Install Node LTS, pnpm, stable x64 MSVC Rust, Visual Studio C++ tooling with a Windows SDK, and WebView2. Use pnpm.cmd in PowerShell where the pnpm PowerShell shim is restricted. Run pnpm install, pnpm tauri dev and pnpm tauri build. Installer output is under `src-tauri/target/release/bundle/nsis` for the default target and `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis` when the target is explicit.

For local media-engine development, use `scripts/media-tools.ps1` to download checksum-verified MPV, FFmpeg and FFprobe. Pass the directory beside the executable as `-Destination` (a folder named `tools`). After reviewing the exact binaries and their redistribution obligations, stage the tools under `src-tauri/resources/tools` and use `scripts/build.ps1 -WithMedia` to bundle them. An unsigned build can prompt Windows SmartScreen.

The Windows base installer includes `install-media.ps1` beside `aurawallpaper.exe`. It downloads the pinned archives directly from upstream, checks both SHA-256 values, and copies the programs to the install directory's `tools` folder. Exit AuraWallpaper from the tray before running the script. Developer staging continues to use `scripts/media-tools.ps1`.

The workspace used Rust 1.100.1, LLVM 21.1.8 and a local MSVC/Windows SDK cache prepared by cargo-xwin because the system Visual Studio installation lacked the C++ workload. If reusing that workspace cache, dot-source `scripts/use-local-toolchain.ps1`. The standard build accepts a regular MSVC installation.

Set `AURAWALLPAPER_DATA_DIR` to an existing dedicated directory when running an isolated application test. The default uses Windows local application data.

## Signed application updates

Generate a release key pair with `pnpm tauri signer generate --write-keys <private-key-path>`. Store the private key outside the checkout. Set the GitHub repository variable `AURA_UPDATER_PUBLIC_KEY` to the contents of the public key file and the Actions secret `TAURI_SIGNING_PRIVATE_KEY` to the contents of the private key file. Set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has a password.

Run **Signed Windows update** for the intended version. It builds the base Windows x64 NSIS installer, signs the updater artifact, and prepares a GitHub release draft with `latest.json` and direct download URLs for unauthenticated clients. Publish the release as latest in a public repository after reviewing the draft. Keep using the same signing key across releases because installed clients trust its public key. The updater signature and Windows Authenticode are separate.

Users on 0.1.1 and earlier install the first signed updater build manually. To verify an upgrade, install the updater-enabled version, publish a newer signed version, and use Settings to check, download, and install it. Local builds without an updater key or feed display the disabled state.
