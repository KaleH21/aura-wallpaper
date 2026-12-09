# Windows Build

Install Node LTS, pnpm, stable x64 MSVC Rust, Visual Studio C++ tooling with a Windows SDK, and WebView2. Use pnpm.cmd in PowerShell where the pnpm PowerShell shim is restricted. Run pnpm install, pnpm tauri dev and pnpm tauri build. Installer output is under `src-tauri/target/release/bundle/nsis` for the default target and `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis` when the target is explicit.

For local media-engine development, use `scripts/media-tools.ps1` to download checksum-verified MPV, FFmpeg and FFprobe. Pass the directory beside the executable as `-Destination` (a folder named `tools`). After reviewing the exact binaries and their redistribution obligations, stage the tools under `src-tauri/resources/tools` and use `scripts/build.ps1 -WithMedia` to bundle them. An unsigned build can prompt Windows SmartScreen.

The workspace used Rust 1.100.1, LLVM 21.1.8 and a local MSVC/Windows SDK cache prepared by cargo-xwin because the system Visual Studio installation lacked the C++ workload. If reusing that workspace cache, dot-source `scripts/use-local-toolchain.ps1`. The standard build accepts a regular MSVC installation.

Set `AURAWALLPAPER_DATA_DIR` to an existing dedicated directory when running an isolated application test. The default uses Windows local application data.
