---
title: 'Hình nền động'
description: 'Đặt video cục bộ làm hình nền bằng trình phát native MPV đang thử nghiệm.'
locale: vi
slug: live-wallpaper
updated: '2026-12-09'
order: 5
group: wallpaper
version: '0.1.0'
status: experimental
---

## Nhập và áp dụng

Bốn hình nền được tạo ở lần mở đầu tiên là ảnh tĩnh. Để phát video, AuraWallpaper cần MPV, FFmpeg và FFprobe trong thư mục `tools` nằm cạnh `aurawallpaper.exe`.

Nếu bộ cài có `install-media.ps1`, hãy thoát AuraWallpaper từ khay hệ thống, mở PowerShell trong thư mục chứa `aurawallpaper.exe` rồi chạy lệnh dưới đây. Script tải các công cụ từ nguồn phát hành và kiểm tra mã SHA-256. Khi hoàn tất, mở lại AuraWallpaper.

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\install-media.ps1
```

Với bộ cài cơ bản cũ hơn, đặt `mpv.exe` và các DLL trong gói [MPV 0.41.0 cho Windows x64](https://github.com/mpv-player/mpv/releases/tag/v0.41.0) cùng với `ffmpeg.exe` và `ffprobe.exe` từ gói [FFmpeg 8.0.1 Essentials ZIP](https://github.com/GyanD/codexffmpeg/releases/tag/8.0.1) vào thư mục `tools`. Sau đó nhập video được hỗ trợ như MP4, mở Chi tiết và áp dụng cho màn hình bạn chọn.

## Ảnh tĩnh dự phòng

AuraWallpaper có thể hiển thị một khung hình tĩnh khi chuẩn bị bản tối ưu hoặc khi không thể nhúng hay giải mã video. Mở Hiệu năng để xem trạng thái phát.
