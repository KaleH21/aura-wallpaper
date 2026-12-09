---
title: 'Live wallpapers'
description: 'Use a local video as wallpaper with the experimental native MPV player.'
locale: en
slug: live-wallpaper
updated: '2026-12-09'
order: 5
group: wallpaper
version: '0.1.0'
status: experimental
---

## Import and apply

The four wallpapers created on first launch are still images. Videos additionally require MPV, FFmpeg and FFprobe in the `tools` folder beside `aurawallpaper.exe`.

If your installer includes `install-media.ps1`, exit AuraWallpaper from the tray, open PowerShell in the folder containing `aurawallpaper.exe`, and run the command below. It downloads the tools from upstream and verifies their SHA-256 values. Reopen AuraWallpaper when it finishes.

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\install-media.ps1
```

For older base installers, place `mpv.exe` and the DLLs from [MPV 0.41.0 for Windows x64](https://github.com/mpv-player/mpv/releases/tag/v0.41.0), plus `ffmpeg.exe` and `ffprobe.exe` from the [FFmpeg 8.0.1 Essentials ZIP](https://github.com/GyanD/codexffmpeg/releases/tag/8.0.1), in the same `tools` folder. Then import a supported video such as MP4, open Details, and apply it to the desired display.

## Static fallback

AuraWallpaper can show a static frame while preparing an optimized version or when native embedding or decoding fails. Open Performance to inspect playback state.
