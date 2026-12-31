# Nghiên cứu nguồn tham khảo — Giai đoạn 0

Ngày kiểm tra: 2026-12-31. Mỗi nguồn được clone shallow vào `./refs/` để xem tại chỗ; thư mục này bị loại khỏi Git bởi `.gitignore`.

## Kết quả nguồn

| Nguồn | Commit gần nhất tại thời điểm kiểm tra | Release mới nhất | Giấy phép | Đánh giá |
|---|---|---|---|---|
| [fursonek/smooth](https://github.com/fursonek/smooth) | `0b93af7`, 2026-12-29 | `v0.7.1`, 2026-12-29 | GPL-3.0-only; file LICENSE là GPLv3 | Nền chính được chọn. Native Rust, một chương trình, Win32/Windows Composition; README mô tả `--try` và có xử lý taskbar. Giữ thông báo bản quyền và tuân thủ nghĩa vụ GPL khi phân phối bản sửa đổi. |
| [networkchannel/smooth-island](https://github.com/networkchannel/smooth-island) | `767ef14`, 2026-12-30 | `v0.6.112`, 2026-12-30 | GPL-3.0-only; file LICENSE là GPLv3 | Fork được tuyên bố dựa hoàn toàn trên Smooth, thêm Dynamic Island; cùng stack Rust/Win32. Ưu tiên khảo sát cách triển khai island, nhưng cần kiểm tra khác biệt so với upstream trước khi lấy từng phần. |
| [Fuwni/dynamic-island-windows](https://github.com/Fuwni/dynamic-island-windows) (Atoll) | `10f5ea1`, 2026-12-28 | `v2.6.0`, 2026-12-28 | MIT; file LICENSE là MIT | Chỉ dùng để tham khảo hành vi/tính năng. Đây là WPF/.NET, không được nhúng vào sản phẩm Rust. API/code từ MIT có thể được tái dùng nếu cần, ghi nhận thông báo MIT; ưu tiên viết lại native Rust như yêu cầu. |
| [quierapro/quiera-island](https://github.com/quierapro/quiera-island) | `2332d19`, 2026-11-08 | `v0.1.6`, 2026-11-08 | GPL-3.0-or-later theo package; file LICENSE là GPLv3 | Có tính năng island hữu ích, nhưng dùng React/Tauri nên không phù hợp kiến trúc một tiến trình Rust không Tauri. Chỉ tham khảo hành vi; không đưa frontend/Tauri vào. |
| [saadkamal/opensky](https://github.com/saadkamal/opensky) | `5a99f75`, 2026-12-31 | `v0.9.22`, 2026-12-30 | MIT; file LICENSE là MIT | Hữu ích để nghiên cứu ranh giới xác nhận hành động, quyền riêng tư và giao diện AI. Dự án dùng Electron/Node; không lấy runtime đó vào Lumen Shell. |

Ngày và release lấy từ GitHub API (`pushed_at`/release mới nhất) ngày 2026-12-31; hash là commit `HEAD` của clone shallow tại lần kiểm tra.

## Lỗi và rủi ro đã thấy

- Atoll có issue mở #34: chọn ảnh widget làm crash, mã `0xC0000374` (heap corruption); #32: không mở; #10: crash lúc khởi động (`0xc0000005` tại `MagSetWindowSource`) khi NVIDIA overlay hoạt động. Issue đóng #18 ghi nhận vấn đề bộ nhớ ở 2.0.1. Đây là báo cáo người dùng, chưa tái hiện.
- Smooth và smooth-island có hoạt động phát hành/commit rất mới. Lần truy vấn issues công khai không tìm thấy tiêu đề/đoạn mô tả trùng từ khóa crash/memory cho smooth-island; các kết quả Smooth có lỗi giao diện và yêu cầu tính năng, chưa xác nhận rò bộ nhớ.
- Quiera có ghi chú “early development” và breaking changes có thể xảy ra; kiến trúc Tauri không khớp yêu cầu.
- OpenSky có issue mở #1185 (tích hợp LongMemory, không phải crash/rò bộ nhớ) và #1163 (chế độ quan sát Windows). Đây không phải bằng chứng về lỗi độ ổn định.
- Kết quả issues dựa trên tối đa 100 issue/trang và tìm từ khóa; không chứng minh không có lỗi khác. Chưa chạy ứng dụng, và không tải/chạy binary hay script cài đặt từ repo tham khảo.
- GitHub Actions run `52982424058` trên `windows-latest` đã hoàn tất xanh ngày 2026-12-31:
  - Smooth: `cargo clippy --workspace --all-targets --locked`, `cargo test --workspace --locked`, `cargo build --release --locked -p smooth-shell` — đều xanh.
  - smooth-island: cùng ba bước Rust — đều xanh.
  - Atoll: `dotnet test` và `dotnet build -c Release` — đều xanh.
  - Quiera: cài pnpm dependencies với lifecycle scripts tắt, frontend build, Rust clippy/test/release build — đều xanh. Đạt kiểm tra kỹ thuật nhưng loại khỏi nền sản phẩm do Tauri.
  - OpenSky: `npm ci --ignore-scripts` và `npm run check` (gồm source checks/tests) — xanh. **Không chạy packaging/build app** vì project dùng Electron và lệnh đóng gói upstream chạy script tải thêm server/binary; không phù hợp yêu cầu Rust-only và giới hạn không chạy script cài đặt bên ngoài.

## Kiến trúc và phần có thể tái dùng

- Giữ Smooth làm nền: workspace Rust hiện có và các API Windows native. Đổi branding theo từng bước, giữ bản quyền/tác giả gốc, không xóa lịch sử/thông báo GPL.
- Xem smooth-island là bản tham khảo GPL dựa trên Smooth. Trước khi chép hoặc port thay đổi phải đối chiếu nguồn gốc, giấy phép và ghi nhận tác giả; bản phân phối kết hợp vẫn phải đáp ứng GPL-3.0.
- Dùng Atoll và Quiera như nguồn yêu cầu/UX, không đưa WPF, .NET, React hay Tauri vào binary.
- Tham khảo OpenSky về xác nhận hành động và thông báo dữ liệu đi ra ngoài; chưa quyết định tái dùng mã MIT. Nếu dùng mã, phải giữ notice MIT và rà soát phụ thuộc.
- Rủi ro kỹ thuật chính: thay thế taskbar và khôi phục khi crash; khác biệt DPI/multi-monitor/Explorer restart; quyền hệ thống và hành động AI; chuỗi cung ứng dependency; nghĩa vụ GPL khi phát hành binary; CI Windows sạch.

## Phạm vi kiểm chứng còn thiếu

Không tuyên bố cả năm ứng dụng đều đã được đóng gói: OpenSky chỉ qua source checks/tests, chưa build thành desktop app. Các build/test trên đây chạy trên GitHub Actions; không cài toolchain cục bộ hoặc chạy ứng dụng tham khảo trên máy người dùng.
