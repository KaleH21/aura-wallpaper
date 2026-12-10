# Windows Build

Install Node LTS, pnpm, stable x64 MSVC Rust, Visual Studio C++ tooling with a Windows SDK, and WebView2. Use pnpm.cmd in PowerShell where the pnpm PowerShell shim is restricted. Run `pnpm install` and use `pnpm tauri dev` for development. Run `scripts/build.ps1` to produce the Windows x64 installer under `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis`.

The build stages and verifies its pinned media tools with `scripts/media-tools.ps1`. The installer then places MPV, FFmpeg and FFprobe in the install directory's `tools` folder. Use the media staging script with `-Destination` pointing at the `tools` folder beside the development executable to test video in a dev build. The staging script also accepts `-ArchiveDirectory` containing the pinned archives named `mpv.zip` and `ffmpeg.zip`.

The release build creates a ZIP in `website/public/downloads/windows/<version>/x64/` with the setup executable in `app/`. Pass `-DownloadDirectory` to write the ZIP elsewhere. The ZIP contains the original setup executable, which can still trigger SmartScreen when unsigned. Review the redistribution obligations for the exact media tools before publishing.

The workspace used Rust 1.100.1, LLVM 21.1.8 and a local MSVC/Windows SDK cache prepared by cargo-xwin because the system Visual Studio installation lacked the C++ workload. If reusing that workspace cache, dot-source `scripts/use-local-toolchain.ps1`. The standard build accepts a regular MSVC installation.

Set `AURAWALLPAPER_DATA_DIR` to an existing dedicated directory when running an isolated application test. The default uses Windows local application data.

## Signed application updates

Generate a release key pair with `pnpm tauri signer generate --write-keys <private-key-path>`. Store the private key outside the checkout. Set the GitHub repository variable `AURA_UPDATER_PUBLIC_KEY` to the contents of the public key file and the Actions secret `TAURI_SIGNING_PRIVATE_KEY` to the contents of the private key file. Set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has a password.

Run **Signed Windows update** for the intended version. It bundles the media tools with the Windows x64 NSIS installer, signs the updater artifact, and prepares a GitHub release draft with the downloadable ZIP and `latest.json`. The updater manifest addresses the signed setup executable directly. Publish the release as latest in a public repository after reviewing the draft. Keep using the same signing key across releases because installed clients trust its public key. The updater signature and Windows Authenticode are separate.

The updater URL step verifies the installer belongs to the draft release and writes the final tagged download URL. If this step fails after the ZIP is attached, run `scripts/set-updater-download-urls.ps1` against the existing draft to repair the manifest before publishing.

Users on 0.1.1 and earlier install the first signed updater build manually. To verify an upgrade, install the updater-enabled version, publish a newer signed version, and use Settings to check, download, and install it. Local builds without an updater key or feed display the disabled state.
