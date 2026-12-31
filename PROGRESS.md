# Tiến độ

## Giai đoạn hiện tại: 1 — Nền shell (hoàn tất)

- Đã xác nhận `git` 2.53.0 và clone 5 repo tham khảo vào `refs/` (đã bị `.gitignore` loại khỏi Git).
- Đã xem LICENSE, commit/release mới nhất và README/manifest của từng nguồn; ghi kết quả trong `RESEARCH.md`.
- Đã ghi kế hoạch các giai đoạn trong `PLAN.md`.
- Người dùng đã tải và đăng nhập GitHub CLI; `gh auth status` xác nhận tài khoản `Minhdeptrai13` với quyền `repo` và `workflow`.
- Đã tạo repo public: https://github.com/Minhdeptrai13/lumen-shell
- Workflow thử trên `windows-latest` tại `.github/workflows/research.yml`; run `52982424058` xanh cho Smooth, smooth-island, Atoll, Quiera. OpenSky source checks/tests xanh; cố ý không đóng gói app vì Electron và script tải binary phụ.
- Lần chạy đầu `52981386721` thất bại do thứ tự cài pnpm/setup-node; đã sửa, push commit `363e2d9`, run kế tiếp xanh.
- Giai đoạn 0 hoàn tất; không cài toolchain hoặc chạy app trên máy người dùng.

## Giai đoạn 1

- Đã đưa mã nền Smooth vào workspace (không đưa `.git` hoặc `refs/`); giữ file LICENSE GPL-3.0 và ghi nhận tác giả.
- Đã đổi tên runtime/display/binary, dùng thư mục `%LOCALAPPDATA%\LumenShell`, đổi URL updater sang repo Lumen Shell.
- Giữ hỗ trợ `--try`, `--restore` và helper guard của Smooth; mặc định không thay taskbar, có test cho default này.
- CI run `52993738579` xanh: format, Clippy, toàn bộ tests, release build, `--version`/`--help`; artifact `lumen-shell-windows-x64` chứa `lumen.exe` đã upload lên Actions.
- Đã commit/push lên `main` (commit hiện tại xem `git log`); không chạy app desktop thực tế. Icon gốc Smooth vẫn được giữ trong source nhưng không nhúng vào binary.
- Giai đoạn 1 không tạo MSI và không xác nhận tương tác taskbar/crash recovery trên máy Windows desktop; đây là giới hạn đã nêu, không phải kiểm thử đã pass.

## Bước tiếp theo

Giai đoạn tiếp theo là Giai đoạn 2; chỉ bắt đầu khi người dùng gõ **“tiếp tục”**.
