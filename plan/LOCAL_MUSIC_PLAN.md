# Kế hoạch phát triển nhạc local cho Aura Wallpaper

## 1. Mục tiêu và phạm vi

Người dùng có thể thêm các bài nhạc trên máy, tạo playlist và nghe ngay trong Aura. Khi đóng cửa sổ chính bằng **X**, nhạc tiếp tục phát và người dùng vẫn điều khiển được từ khay hệ thống, phím media và bảng điều khiển media của Windows. Khi cần nhìn thấy bài đang phát trong lúc làm việc, người dùng có thể mở **Trình phát thu nhỏ** từ khay hệ thống và ghim nó trên các cửa sổ khác.

**Phạm vi bản đầu** gồm chọn nhiều file MP3, FLAC hoặc WAV, thư viện có tìm kiếm, playlist, hàng đợi, phát/tạm dừng, bài trước/sau, tua, âm lượng, phát ngẫu nhiên, lặp và điều khiển nền. Dùng file tại vị trí gốc để tránh nhân đôi dung lượng. Ảnh bìa và metadata lấy từ file khi có, với tên file và hình mặc định làm phương án dự phòng.

**Các bản sau** có thể bổ sung nhập cả thư mục, `.m3u`, hẹn giờ, chế độ kết hợp hình nền với playlist và nguồn nhạc online. Bản đầu hoạt động offline và không cần tài khoản.

## 2. Luồng sử dụng và quy tắc nghiệp vụ

| Tình huống | Hành vi mong đợi |
|---|---|
| Mở mục **Nhạc** lần đầu | Thấy nút **Thêm tệp nhạc**. Sau khi chọn nhiều file, Aura hiển thị số bài đã thêm và lý do của từng file bị bỏ qua. Có thể phát ngay bài vừa thêm. |
| Phát bài và quản lý hàng đợi | Chọn **Phát** trong thư viện hoặc playlist sẽ bắt đầu hàng đợi từ danh sách đang xem. **Phát tiếp theo** chèn sau bài hiện tại. **Thêm vào hàng đợi** nối vào cuối. Tạo, đổi tên hoặc xóa playlist không xóa bài trong thư viện. |
| Đóng cửa sổ chính bằng **X** | Giải phóng WebView chính. Nhạc và hàng đợi tiếp tục theo trạng thái hiện tại. Menu **Nhạc** trong khay hệ thống hiển thị tên bài, **Phát/Tạm dừng**, **Bài trước**, **Bài tiếp**, **Dừng** và **Mở trình phát thu nhỏ**. Hướng dẫn vị trí này một lần khi người dùng đóng cửa sổ lần đầu trong lúc phát nhạc. |
| Thu nhỏ cửa sổ bằng **–** | Cửa sổ thu xuống thanh tác vụ theo hành vi Windows. Trạng thái nhạc giữ nguyên. |
| Mở hoặc đóng trình phát thu nhỏ | Có thể mở từ trang **Nhạc** hoặc khay hệ thống. Nút **Ghim** đặt cửa sổ lên trên khi người dùng muốn. Đóng trình phát thu nhỏ giải phóng WebView của cửa sổ đó và nhạc vẫn tiếp tục. |
| Bấm phím media khi đang dùng app khác | Windows định tuyến lệnh đến phiên media được chọn. Aura đồng bộ tên bài, ảnh bìa nếu có, trạng thái phát và các nút khả dụng với System Media Transport Controls (SMTC). Vị trí hiển thị có thể khác giữa Windows 10 và 11. |
| Mở lại Aura | Thanh phát hiển thị đúng bài, vị trí, hàng đợi và âm lượng hiện tại. Khi mở lại sau khi đã thoát ứng dụng, khôi phục hàng đợi và âm lượng ở trạng thái dừng. Người dùng chủ động bấm phát. |
| Bấm **Tạm dừng**, **Dừng nhạc** hoặc **Thoát Aura** | Tạm dừng giữ vị trí. Dừng nhạc giải phóng tiến trình MPV audio và phiên SMTC, vẫn giữ hàng đợi để phát lại. Thoát Aura dừng nhạc, dừng hình nền động và giải phóng tài nguyên của cả hai. |
| File trùng, bị di chuyển hoặc bị lỗi | Nhập lại cùng đường dẫn không tạo bản ghi mới. File thiếu có thao tác **Chọn lại tệp** hoặc **Xóa khỏi thư viện**. Khi phát hàng đợi, bỏ qua bài lỗi và báo lý do. Nếu cả lượt đều lỗi, dừng để tránh lặp vô hạn. Xóa khỏi thư viện chỉ xóa tham chiếu trong Aura. |

**Quy tắc phát.** Mặc định hết hàng đợi thì dừng. Hỗ trợ lặp một bài hoặc cả hàng đợi. Phát ngẫu nhiên đi hết các bài khả dụng trong một lượt, và **Bài trước** dùng lịch sử thực phát. Đổi hình nền hoặc bật Game Mode tác động lên phiên hình nền theo chính sách hiện có. Lệnh dừng nhạc và lệnh dừng hình nền có nhãn riêng trong tray.

## 3. Thiết kế giao diện

| Khu vực | Thiết kế đề xuất |
|---|---|
| **Trang Nhạc** | Một mục **Nhạc** trong điều hướng chính. Bên trong có **Thư viện** và **Playlist**, ô tìm theo tên bài hoặc nghệ sĩ và nút **Thêm tệp nhạc**. Dùng danh sách gọn có ảnh bìa, tên, nghệ sĩ và thời lượng. Menu từng dòng chứa thao tác hàng đợi và playlist. |
| **Thanh phát trong Aura** | Đặt ở đáy cửa sổ. Hiện bài đang phát, bài trước/sau, phát/tạm dừng, thanh tua, âm lượng và nút mở hàng đợi. Giữ thanh phát khi chuyển sang màn hình hình nền nếu có bài đã chọn. Ở cửa sổ hẹp, ưu tiên tên bài, nút phát/tạm dừng và bài tiếp. Các thao tác còn lại vẫn truy cập được qua nút mở rộng. |
| **Trình phát thu nhỏ** | Hiển thị ảnh bìa, tên bài, nghệ sĩ, phát/tạm dừng, trước/sau, thanh tiến độ và điều khiển âm lượng có thể mở rộng. Có nút **Ghim**, **Mở Nhạc** và **Đóng**. Chỉ tạo cửa sổ khi được mở. Mặc định ghim tắt để tránh che nội dung đang làm việc. |
| **Khay hệ thống và Windows** | Menu tray dùng thao tác native để phản hồi kể cả khi hai WebView đã đóng. SMTC cung cấp điều khiển media chuẩn Windows. Trình phát thu nhỏ là điểm điều khiển trực quan khi người dùng muốn tự chọn vị trí hiển thị. |

Dùng màu, typography, nút và theme hiện có của Aura. Nhãn điều khiển hỗ trợ tiếng Việt và tiếng Anh. Nút biểu tượng có tên truy cập và tooltip, focus rõ khi dùng bàn phím. Thanh tua và âm lượng hỗ trợ phím mũi tên. Kiểm tra theme sáng/tối, reduced motion, tên bài dài và Windows scaling 125%/150%. Chỉ tải metadata và ảnh bìa theo nhu cầu, với ảnh mặc định cho bài thiếu ảnh.

## 4. Thiết kế kỹ thuật

- **Rust quản lý phiên nhạc.** Tạo một bộ điều phối nhạc riêng khỏi phiên MPV WorkerW của hình nền. Tái sử dụng tìm executable và mẫu quản lý IPC/process hiện có. Chạy tối đa một MPV audio với video tắt, chỉ khởi tạo khi phát, dùng named pipe riêng và giải phóng khi dừng, hết hàng đợi hoặc thoát. Xử lý yêu cầu và sự kiện theo thứ tự, giới hạn hàng lệnh và bỏ qua sự kiện từ phiên đã kết thúc. Công việc đọc file, probe và IPC chạy ngoài luồng giao diện. [Kiến trúc hiện tại](../docs/ARCHITECTURE.md) · [MPV Manual](https://mpv.io/manual/stable/)
- **Tray, SMTC và React dùng chung trạng thái.** Cả ba gửi lệnh vào cùng bộ điều phối Rust. React gọi Tauri qua kiểu dữ liệu rõ ràng, lấy snapshot có phiên bản khi mở cửa sổ và nhận sự kiện cập nhật. Khi đóng cửa sổ, hủy listener và timer. Tính tiến độ giữa các mốc đồng bộ ở giao diện đang hiển thị để hạn chế polling và ghi SQLite.
- **Xác minh SMTC sớm.** Thử `ISystemMediaTransportControlsInterop::GetForWindow` với HWND top-level native do Rust quản lý, độc lập với WebView. Dùng HWND lâu dài hiện có nếu spike xác nhận phù hợp. Kiểm tra metadata, phím media, chuyển bài sau khi đóng cửa sổ và gỡ phiên khi dừng. Bọc COM/WinRT trong module Windows, quản lý rõ vòng đời callback và HWND. Menu tray và trình phát thu nhỏ vẫn là đường điều khiển trực tiếp nếu SMTC tạm thời không khả dụng. [Win32 GetForWindow](https://learn.microsoft.com/en-us/windows/win32/api/systemmediatransportcontrolsinterop/nf-systemmediatransportcontrolsinterop-isystemmediatransportcontrolsinterop-getforwindow) · [Manual SMTC](https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/system-media-transport-controls)
- **SQLite lưu thư viện, playlist và tùy chọn.** Thêm migration cho bài nhạc, playlist nhạc, thứ tự bài và snapshot hàng đợi. Lưu đường dẫn gốc, metadata cần hiển thị, âm lượng và chế độ lặp/ngẫu nhiên. Giữ dữ liệu nhạc độc lập với bảng playlist hình nền. Cập nhật thứ tự và xóa tham chiếu bằng transaction. Đọc thư viện có phân trang từ Rust. Kiểm tra migration trên cơ sở dữ liệu bản hiện có.
- **Giới hạn truy cập file.** Dùng hộp thoại chọn file native. Backend kiểm tra đường dẫn local, file tồn tại và định dạng có thể đọc. Các lệnh phát chỉ nhận ID bài đã nhập. Ảnh bìa chỉ được cấp cho UI thông qua cache đã giới hạn phạm vi. Xử lý file lỗi riêng lẻ và giới hạn thời gian probe, số lần thử lại cùng kích thước ảnh được giải mã.

## 5. Thứ tự triển khai

| Giai đoạn | Công việc | Điều kiện hoàn thành |
|---|---|---|
| **1. Prototype native** | Chạy MPV audio từ Rust, phát một file mẫu, điều khiển qua tray, thử SMTC trên Windows 10/11. Đo baseline trước khi thêm nhạc. | Nhạc chạy khi WebView chính đã đóng. Tray điều khiển được. Có kết quả thực tế về phím media, SMTC và việc kết thúc MPV. |
| **2. Thư viện và playback** | Thêm migration, nhập file, đọc metadata, phân trang, playlist, hàng đợi và trạng thái phát. Nối lệnh tray vào bộ điều phối. | Nhập và nghe offline được cả ba định dạng. Có kiểm thử migration, file lỗi và các chuyển trạng thái hàng đợi. |
| **3. Giao diện và điều khiển Windows** | Xây trang Nhạc, thanh phát, hàng đợi, trình phát thu nhỏ, bản dịch và tích hợp SMTC theo kết quả prototype. | Thao tác từ các điểm điều khiển đều đồng bộ. Kiểm tra bàn phím, theme sáng/tối, bố cục hẹp và hành vi ghim cửa sổ. |
| **4. Nghiệm thu bản đóng gói** | Chạy bộ kiểm tra frontend/Rust, thử bản Windows đóng gói trên desktop thật, đo tài nguyên, kiểm tra nâng cấp từ bản cũ và cập nhật tài liệu. | Đạt các tiêu chí bên dưới. Ghi rõ phiên bản Windows, bản build, trường hợp đã chạy và mọi lỗi còn mở. |

## 6. Tiêu chí nghiệm thu và kiểm thử

- **Chạy offline.** Ngắt mạng, nhập và phát được MP3, FLAC, WAV. Thử đường dẫn Unicode, file thiếu metadata, file trùng, file hỏng, file bị đổi tên và file được chọn lại.
- **Điều khiển sau khi đóng cửa sổ.** Trong lúc phát, bấm **X** và xác nhận nhạc còn chạy, WebView chính được giải phóng, tray điều khiển được, SMTC phản ánh đúng bài và phím media hoạt động khi Windows chọn phiên Aura. Mở lại cửa sổ mà bài và vị trí phát không bị khởi động lại.
- **Trình phát thu nhỏ.** Mở từ tray khi cửa sổ chính đóng. Thử ghim, bỏ ghim, tua, đổi âm lượng và chuyển bài. Đóng cửa sổ thu nhỏ và xác nhận WebView tương ứng được giải phóng trong khi nhạc vẫn chạy.
- **Dừng và dọn tài nguyên.** Thử liên tiếp phát, dừng, phát lại, chuyển bài và thoát. Xác nhận tối đa một MPV audio khi phát, tiến trình và phiên SMTC được giải phóng khi dừng, và hàng đợi vẫn chính xác khi thao tác nhanh từ nhiều nơi.
- **Hồi quy hình nền.** Giữ nhạc chạy trong khi đổi hoặc dừng hình nền, thay đổi thiết lập nhiều màn hình và chuyển Game Mode. Kiểm tra độc lập với hình nền tĩnh và live wallpaper. Chạy trên Windows 10/11 x64 và thử lại sau sleep/wake hoặc đổi thiết bị âm thanh.
- **Hiệu năng.** Cùng bộ file và cấu hình máy, đo CPU, working set, private bytes và số tiến trình trong các trạng thái chỉ có hình nền, thêm nhạc khi đóng cả hai cửa sổ, mở trình phát thu nhỏ và sau khi dừng nhạc. Lặp lại kiểm tra đóng/mở để phát hiện tài nguyên tích lũy. Ghi số đo thực tế trong [báo cáo hiệu năng](../docs/PERFORMANCE.md).
- **Kiểm tra tự động và tài liệu.** Chạy `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test` trong phạm vi tương ứng. Ưu tiên regression test cho migration, thứ tự hàng đợi, bỏ qua file lỗi và đồng bộ snapshot. Khi triển khai, cập nhật roadmap, changelog, hướng dẫn sử dụng, kiến trúc và tài liệu kỹ thuật liên quan. Ghi các kiểm tra đã chạy trước khi đánh dấu milestone hoàn thành.
