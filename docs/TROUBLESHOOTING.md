# Troubleshooting

If Cargo cannot find the linker or Windows libraries, verify the Visual Studio C++ workload and Windows SDK. If the management window fails to open, verify WebView2. If Explorer desktop integration or hardware decoding fails, check static wallpaper and record the Windows build and GPU driver version in the issue.

## LNK4099 with the local toolchain

The local xwin cache includes CRT libraries that reference debug symbol files absent from the cache. The linker can still produce and launch the executable. A line such as `Running target\x86_64-pc-windows-msvc\debug\aurawallpaper.exe` confirms that Tauri reached the launch step. Reload `scripts/use-local-toolchain.ps1` before the next build to suppress LNK4099 for the local LLVM linker.
