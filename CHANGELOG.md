# Changelog

## Unreleased

- Set the Windows lock screen picture from a library image or a still frame from a live wallpaper.

## 1.0.3

- Introduce the new music tools on the AuraWallpaper and product website homepages.

- Save YouTube videos and playlists in Music and open them in an official embedded player or the browser.

- Add an offline music library for MP3, FLAC and WAV files, with playlists, search and a playback queue.
- Keep music playing after the main window closes. Control it from the tray, a pinnable mini player or Windows media controls.

## 1.0.2

- Add a toolbar bell that marks available updates and opens the shared update controls.

## 1.0.1

- Preview live wallpapers in Details with a short, muted video and reduced-motion support.
- Keep the active video playing while preparing a replacement for a different profile. Keep Eco playback active on battery.
- Bound video size, frame rate, packet buffering and software decoder threads across the four profiles. Skip audio decoding for wallpaper playback.
- Clarify the tray command that exits Aura and stops playback. Closing the management window releases WebView2 while the tray engine keeps playing.
- Hide releases below 1.0.0 from the public downloads and changelog.

## 1.0.0

- Bundle MPV, FFmpeg and FFprobe in the Windows installer for live wallpapers.
- Package the Windows x64 setup executable in a ZIP for the website download.

- Restore missing files for the four built-in wallpapers at startup while keeping favorites and history.
- Report missing MPV immediately when applying an existing live wallpaper.

## 0.1.2

- Added signed update checks at startup and an install action in Settings for builds configured with an update feed.

## 0.1.1

- Keep live wallpaper playback active when AuraWallpaper itself covers the screen. Select an Explorer WorkerW window that covers the target monitor.

- Added a branded startup screen and reorganized Playlists, Downloads, Performance, and Settings for compact and wide desktop windows.

- Refined desktop navigation, wallpaper browsing, details, discovery, downloads, playlists, scheduling, performance, and settings in both themes. Added loading, retry, and action feedback to the library and wallpaper controls.

- Added the static AuraWallpaper website source, bilingual guides and build-time Windows release management.
- Added platform and version folders for static installer downloads and attached the Windows x64 0.1.0 base preview to the website.
- Updated website theme and language controls to icons, shortened navigation and menu transitions, and switched wallpaper fallbacks to WebP.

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
