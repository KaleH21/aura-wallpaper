# Technical Decisions

Use Tauri for management and tray lifecycle, windows-rs for Win32 integration, and MPV outside the WebView for live wallpaper. Use bundled SQLite for metadata. Keep dependency redistribution separate from development tooling so that licenses and checksums can be reviewed for the exact binaries.
