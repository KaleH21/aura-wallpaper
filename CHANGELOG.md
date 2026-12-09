# Changelog

## Unreleased

- Added the static AuraWallpaper website source, bilingual guides and build-time Windows release management.

- Balanced and Eco automatically prepare and reuse smaller wallpaper videos, with lower targets when MPV reports software decoding.
- Bound MPV's packet buffering in lower profiles and release paused Balanced playback after sustained full-screen coverage.
- Fixed native video playback in Balanced, Quality, and Custom profiles by passing MPV its supported automatic audio-track selection option. Wallpapers still start muted.

## 0.1.0

- Added the Tauri desktop shell, tray, single-instance handling and bilingual library.
- Added local SQLite migrations and procedural sample artwork.
- Added Win32 static wallpaper and the MPV native playback integration for Windows testing.
- Added interval and day/night schedules, startup, HTTPS downloads and a process-tree resource dashboard.
- Verified native WorkerW playback and MPV cleanup on Windows build 26300.
- Built and smoke-tested an unsigned NSIS installer and measured tray and WebView resource use.
