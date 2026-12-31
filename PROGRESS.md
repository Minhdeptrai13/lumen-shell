# Tiến độ

## Giai đoạn hiện tại: 1 — Nền shell (đang thực hiện)

- Đã xác nhận `git` 2.53.0 và clone 5 repo tham khảo vào `refs/` (đã bị `.gitignore` loại khỏi Git).
- Đã xem LICENSE, commit/release mới nhất và README/manifest của từng nguồn; ghi kết quả trong `RESEARCH.md`.
- Đã ghi kế hoạch các giai đoạn trong `PLAN.md`.
- Người dùng đã tải và đăng nhập GitHub CLI; `gh auth status` xác nhận tài khoản `Minhdeptrai13` với quyền `repo` và `workflow`.
- Đã tạo repo public: https://github.com/Minhdeptrai13/lumen-shell
- Workflow thử trên `windows-latest` tại `.github/workflows/research.yml`; run `52982424058` xanh cho Smooth, smooth-island, Atoll, Quiera. OpenSky source checks/tests xanh; cố ý không đóng gói app vì Electron và script tải binary phụ.
- Lần chạy đầu `52981386721` thất bại do thứ tự cài pnpm/setup-node; đã sửa, push commit `363e2d9`, run kế tiếp xanh.
- Chưa có app Lumen Shell; chưa có artifact để tải. Không cài hoặc chạy toolchain trên máy người dùng.

## Giai đoạn 1

- Đã đưa mã nền Smooth vào workspace (không đưa `.git` hoặc `refs/`); giữ file LICENSE GPL-3.0 và ghi nhận tác giả.
- Đã đổi tên runtime/display/binary, dùng thư mục `%LOCALAPPDATA%\LumenShell`, đổi URL updater sang repo Lumen Shell.
- Giữ hỗ trợ `--try`, `--restore` và helper guard của Smooth; mặc định không thay taskbar, có test cho default này.
- Đã thêm `.github/workflows/ci.yml` chạy fmt/clippy/test/release build/CLI smoke check và upload `lumen.exe`.
- Chưa chạy CI cho app, chưa commit/push giai đoạn 1, chưa chạy app trên desktop. Icon `.ico` hiện vẫn là asset Smooth gốc.
