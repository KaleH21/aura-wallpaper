# Technical Decisions

Use Tauri for management and tray lifecycle, windows-rs for Win32 integration, and MPV outside the WebView for live wallpaper. Use bundled SQLite for metadata. Keep dependency redistribution separate from development tooling so that licenses and checksums can be reviewed for the exact binaries.

Keep desktop playback in the existing tray core when the management window closes. Limit the WebView to one muted, generated preview clip at a time. Apply the profile's quality limits to the desktop source and retain the currently playing clip while the matching variant is prepared.

Use the documented Windows picture API for the lock screen. Windows exposes picture, slideshow and Spotlight background modes. Aura reuses the library JPEG for images and videos, so applying a picture needs no additional media process. [Windows lock screen personalization](https://support.microsoft.com/en-us/windows/experience/personalization/customize-the-lock-screen-in-windows) · [LockScreen.SetImageFileAsync](https://learn.microsoft.com/en-us/uwp/api/windows.system.userprofile.lockscreen.setimagefileasync)

Use the bundled MPV for offline music. A separate audio-only child lets the wallpaper engine release its video hosts during fullscreen, display and power changes without affecting the selected music. A native host owns SMTC so the media session follows playback and stays independent of either WebView. The mini player is created on demand and offers optional pinning.

Use the official YouTube player inside a cross-origin iframe, with only YouTube embed destinations allowed by the app CSP. The WebView2 adapter adds the installed app identifier to matching document requests. Keeping the official controls in the iframe preserves YouTube's own playback restrictions and keeps third-party scripts outside Aura's app origin. [YouTube developer policies](https://developers.google.com/youtube/terms/developer-policies)
