# Kế hoạch Lumen Shell

## Giai đoạn 0 — Nghiên cứu và dựng CI

- [x] Ghi lại license, commit/release và đánh giá kiến trúc năm nguồn.
- [x] Thêm `.gitignore`, loại `refs/` khỏi Git.
- [x] Tạo repo GitHub public `lumen-shell`.
- [x] Dựng GitHub Actions trên `windows-latest`, thử build/test các nguồn phù hợp từ source (không chạy app hay script cài đặt).
- [x] Ghi kết quả, rủi ro và giới hạn kiểm chứng trong `RESEARCH.md`.

## Giai đoạn 1 — Nền shell

- [x] Dựng nền Rust native từ Smooth, giữ LICENSE GPL-3.0 gốc.
- [x] Đổi tên sản phẩm và binary thành Lumen Shell / `lumen.exe`; config sang `%LOCALAPPDATA%\LumenShell`.
- [x] Giữ `--try`, `--restore` và guard khôi phục taskbar; đặt thay taskbar mặc định tắt.
- [x] CI `52993738579` xanh: `cargo fmt`, `cargo clippy`, `cargo test`, release build, CLI `--version`/`--help`; artifact `lumen-shell-windows-x64` đã upload.
- [x] Ghi rõ giới hạn: chưa chạy thử giao diện/taskbar trên desktop thực; chưa phát hành MSI.

## Giai đoạn 2 — Dynamic Island

- [x] Nối Home panel với media/lyrics, thông báo, timer/Pomodoro và stash clipboard (đã có trong mã nền; lyrics bật riêng).
- [x] Bổ sung test xác nhận các widget Home chính bật mặc định và preset focus/timer.
- [x] Ghi cơ chế scheduling demand-driven và quy trình đo idle CPU/RAM vào `PERF.md`; chưa ghi số đo giả.
- [x] Dynamic Island giả lập tách khỏi taskbar, nằm giữa mép trên; có thể tắt trong Settings → Islands → Pill.
- [ ] Chỉ điền số liệu benchmark thực tế sau khi người dùng gửi kết quả Windows desktop.

## Giai đoạn 3 — Trợ lý AI

- Bắt đầu bằng chat chữ trong island; voice sau.
- API key hoặc model local chỉ được nạp khi dùng; lưu key qua Windows Credential Manager.
- Xác nhận trước thao tác có tác động; phím dừng khẩn cấp, action log, không nhập mật khẩu/điều khiển cửa sổ admin.
- Nội dung màn hình/web là dữ liệu, không phải lệnh người dùng; báo rõ trước khi gửi screenshot ra ngoài.

## Giai đoạn 4 — Ưu tiên app đang dùng (tắt mặc định)

- Chỉ áp dụng EcoQoS/priority cho tiến trình nền cùng user; bỏ qua game anti-cheat, app phát âm thanh/gọi video và tiến trình hệ thống.
- Không inject DLL/ép giải phóng RAM; hoàn tác khi tắt/thoát/crash.
- Đo trước/sau; bỏ tính năng nếu không có lợi ích rõ.

## Giai đoạn 5 — MSI

- Dùng WiX trên CI để tạo `LumenShell.msi`; lựa chọn per-user không admin hoặc per-machine có UAC.
- Upgrade giữ config; uninstall phục hồi taskbar/tắt startup.
- Đính kèm GPL-3.0 và THIRD_PARTY_NOTICES; CI upload MSI.

## Giai đoạn 6 — Kiểm thử

- Viết `TESTING.md` cho hai chế độ cài, multi-monitor/DPI, sleep-resume, Explorer restart và chạy lâu.
- Mỗi lỗi người dùng báo cần bước tái hiện và kiểm chứng sửa lỗi.

## Quy trình mỗi giai đoạn

Hoàn tất tài liệu/test của giai đoạn, commit và push; theo dõi Actions bằng `gh run watch`, khi lỗi dùng `gh run view --log-failed`, sửa đến xanh, đưa lệnh `gh run download`, báo cáo ngắn, rồi dừng chờ người dùng gõ **“tiếp tục”**.
