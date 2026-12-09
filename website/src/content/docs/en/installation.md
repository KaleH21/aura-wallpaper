---
title: 'Installation'
description: 'Install the Windows x64 NSIS package after verifying its source and checksum.'
locale: en
slug: installation
updated: '2026-12-09'
order: 2
group: start
version: '0.1.0'
status: available
---

## Before running the installer

Check the download page for an approved installer and its SHA-256. The package targets the current user and uses Microsoft Edge WebView2.

## Install and open

Run the verified installer and follow the prompts. If Windows shows a warning, review the publisher, source and checksum before proceeding. Open AuraWallpaper from Start after installation.

## SHA-256

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\AuraWallpaper-setup.exe
```

> Replace the example filename with the one you downloaded, then compare the result against the release checksum.
