---
title: 'Tối ưu video'
description: 'Tìm hiểu video biến thể được lưu lại và tác động khi giải mã bằng phần mềm.'
locale: vi
slug: video-optimization
updated: '2026-12-09'
order: 13
group: performance
version: '0.1.0'
status: experimental
---

## Biến thể tự động

Balanced có mục tiêu tối đa 1920×1080 ở 24 fps. Eco có mục tiêu tối đa 1280×720 ở 15 fps. FFmpeg giữ tỷ lệ khung hình nguồn. Video biến thể đã tạo có thể dùng lại.

## Giải mã phần mềm

Khi trình phát báo giải mã bằng phần mềm, Balanced có thể hạ mục tiêu xuống 1280×720 ở 24 fps và Eco xuống 960×540 ở 15 fps. Ảnh tĩnh dự phòng có thể hiện trong lúc mã hóa.
