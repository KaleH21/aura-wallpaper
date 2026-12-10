# Technical Decisions

Use Tauri for management and tray lifecycle, windows-rs for Win32 integration, and MPV outside the WebView for live wallpaper. Use bundled SQLite for metadata. Keep dependency redistribution separate from development tooling so that licenses and checksums can be reviewed for the exact binaries.

Keep desktop playback in the existing tray core when the management window closes. Limit the WebView to one muted, generated preview clip at a time. Apply the profile's quality limits to the desktop source and retain the currently playing clip while the matching variant is prepared.
