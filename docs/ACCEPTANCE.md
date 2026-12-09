# AuraWallpaper 0.1.0 Preview Acceptance

The preview covers a native Windows management application and a native MPV wallpaper engine. Production acceptance requires additional compatibility, performance and redistribution checks.

## Local artifacts

| NSIS executable | SHA-256 |
| --- | --- |
| `AuraWallpaper_0.1.0_x64-base-setup.exe` | `9048bcd389b1f421a0a7def07694c423388c2b5d1f73dd3ff81933c06499fe49` |
| `AuraWallpaper_0.1.0_x64-media-preview-setup.exe` | `7f742b0e75fdae7dc7299e9e114f78274d12101f7340e134450c4b5639e010d7` |
| `AuraWallpaper_0.1.0_x64-optimized-media-setup.exe` | `c128cfb326c6fbb4c739e1929de10c0fdb69683e108e8aba4b08132885026b74` |

The builds are unsigned. The media builds are for local preview use. The optimized installer was extracted and its application executable and media tools matched the tested local build and staged binaries. Review the exact bundled builds and corresponding source and notices before public redistribution.

## Verification

| Area | Evidence |
| --- | --- |
| Frontend | ESLint, TypeScript strict check, Vite production build and two Vitest/React Testing Library tests passed. |
| Rust and SQLite | Formatting and Clippy passed. Five Rust tests cover migrations, local import, duplicate detection, search, favorites, history, performance policy, day/night selection and URL validation. |
| WorkerW and MPV | An integration test created a host on Windows build 26300, probed and decoded a generated H.264 clip, queried its video output, sent pause and resume commands and checked process exit through a Windows handle. On this host, monitor enumeration required GDI fallback. |
| Installer | Both unsigned x64 NSIS previews installed and uninstalled in isolated smoke tests. The tests verified background startup, single-instance opening, WebView2 descendants disappearing after window close, and the tray core staying alive. Installed MPV, FFmpeg, FFprobe and Vulkan DLL hashes matched the checksum-verified staging files. |
| Local workflows | Static wallpaper paths, playlists, day/night rules, startup settings and direct HTTPS downloads are implemented. Windows shell application, crash recovery, scheduled transitions, downloads and startup still need scenario-level acceptance. |
| Performance | [Measured working sets and CPU](PERFORMANCE.md) are available for the preview tray and WebView. 1080p hardware decode, integrated GPUs, gaming and long-running stability remain unmeasured. |

Before production release, run the interactive [Windows checklist](TESTING.md) on Windows 10 and 11. Verify Desktop Icons, taskbar, Start, Windows+D and context menus throughout playback, Explorer restart, login, display changes, sleep and wake. Verify closed-window and stopped-player resource release. Review all redistribution terms and sign the final package.

Features beyond the preview include completion of provider catalog adapters and manifest import, advanced download controls and storage selection, full metadata editing and bulk library operations, calendar/weekday playlist rules, per-monitor policy options, fuller playback controls, GPU/decoder measurement and production logging.
