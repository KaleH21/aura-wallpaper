---
title: 'Video optimization'
description: 'Understand cached video variants and how software decoding changes targets.'
locale: en
slug: video-optimization
updated: '2026-12-09'
order: 13
group: performance
version: '0.1.0'
status: experimental
---

## Automatic variants

Balanced targets up to 1920×1080 at 24 fps. Eco targets up to 1280×720 at 15 fps. FFmpeg preserves the source aspect ratio. A generated variant can be reused.

## Software decoding

When the player reports software decoding, Balanced can target up to 1280×720 at 24 fps and Eco up to 960×540 at 15 fps. The fallback still image can remain visible during encoding.
