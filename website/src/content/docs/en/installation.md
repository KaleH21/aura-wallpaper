---
title: 'Installation'
description: 'Extract and install the Windows x64 download after verifying its source and checksum.'
locale: en
slug: installation
updated: '2026-12-10'
order: 2
group: start
version: '1.0.3'
status: available
---

## Before running the installer

Check the download page for an approved installer and its SHA-256. The package targets the current user and uses Microsoft Edge WebView2.

## Install and open

1. Download the Windows x64 package from the download page and verify its SHA-256.
2. For a ZIP download, select **Extract All** in File Explorer, then open the extracted `app` folder.
3. Run the setup executable and follow the prompts. If Windows shows a warning, review the publisher, source and checksum before proceeding.
4. Open AuraWallpaper from Start. The Windows installer includes MPV, FFmpeg and FFprobe for live wallpapers.

## SHA-256

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\AuraWallpaper_1.0.3_x64.zip
```

> Replace the example filename with the one you downloaded, then compare the result against the release checksum.
