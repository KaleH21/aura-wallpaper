---
title: 'Cài đặt'
description: 'Cài gói NSIS cho Windows x64 sau khi kiểm tra nguồn tải và mã SHA-256.'
locale: vi
slug: installation
updated: '2026-12-09'
order: 2
group: start
version: '0.1.0'
status: available
---

## Trước khi chạy bộ cài

Kiểm tra bộ cài đã được duyệt và mã SHA-256 trên trang tải xuống. Gói cài đặt cho người dùng hiện tại và dùng Microsoft Edge WebView2.

## Cài và mở ứng dụng

Chạy bộ cài đã xác minh rồi làm theo hướng dẫn. Nếu Windows cảnh báo, kiểm tra nhà phát hành, nguồn và mã SHA-256 trước khi tiếp tục. Mở AuraWallpaper từ Start sau khi cài.

## SHA-256

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\AuraWallpaper-setup.exe
```

> Thay tên tệp ví dụ bằng tệp vừa tải, rồi đối chiếu kết quả với mã kiểm tra của bản phát hành.
