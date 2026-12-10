---
title: 'Cài đặt'
description: 'Giải nén và cài gói Windows x64 sau khi kiểm tra nguồn tải và mã SHA-256.'
locale: vi
slug: installation
updated: '2026-12-09'
order: 2
group: start
version: '1.0.1'
status: available
---

## Trước khi chạy bộ cài

Kiểm tra bộ cài đã được duyệt và mã SHA-256 trên trang tải xuống. Gói cài đặt cho người dùng hiện tại và dùng Microsoft Edge WebView2.

## Cài và mở ứng dụng

1. Tải gói Windows x64 từ trang tải xuống và kiểm tra mã SHA-256.
2. Với tệp ZIP, chọn **Extract All** (Giải nén tất cả) trong File Explorer rồi mở thư mục `app` đã giải nén.
3. Chạy tệp cài đặt và làm theo hướng dẫn. Nếu Windows cảnh báo, kiểm tra nhà phát hành, nguồn và mã SHA-256 trước khi tiếp tục.
4. Mở AuraWallpaper từ Start. Bộ cài Windows tích hợp MPV, FFmpeg và FFprobe cho hình nền động.

## SHA-256

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\AuraWallpaper_1.0.1_x64.zip
```

> Thay tên tệp ví dụ bằng tệp vừa tải, rồi đối chiếu kết quả với mã kiểm tra của bản phát hành.
