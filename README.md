# Lumen Shell

Shell Windows 11 viết bằng Rust native, dựa trên [Smooth](https://github.com/fursonek/smooth). Bản quyền và giấy phép GPL-3.0 của các tác giả Smooth được giữ nguyên; xem [`LICENSE`](LICENSE). Bản quyền phần sửa đổi thuộc Lumen Shell contributors.

## Trạng thái

Đang phát triển. Chưa phát hành MSI; chưa hoàn tất kiểm thử giao diện trên máy Windows thực. Lumen Shell không nhúng Electron, Tauri hoặc .NET.

## Chạy thử

Artifact `lumen.exe` được tạo trên GitHub Actions, không build trên máy người dùng:

```powershell
.\lumen.exe --try       # chạy cạnh taskbar Windows, không thay thế taskbar
.\lumen.exe --restore   # yêu cầu khôi phục taskbar nếu đã bị ẩn
```

Taskbar replacement mặc định tắt. Không có thay đổi registry hoặc taskbar nào được thực hiện khi build CI; chưa chạy binary trên máy phát triển.

Muốn Lumen thay taskbar Windows khi chạy bình thường: mở **Settings → General → Replace the taskbar** và bật công tắc. `--try` luôn giữ taskbar Windows để thử cạnh nhau. Icon Lumen dùng bốn ô cửa sổ và tia sáng trung tâm; nguồn vector và `.ico` nằm trong `crates/shell/res/`.

Lumen không sửa góc cửa sổ của File Explorer hoặc ứng dụng khác. Góc cửa sổ đó do Windows/DWM quản lý; Lumen chỉ có thể tạo kiểu cho cửa sổ của chính nó, không inject vào Explorer.

Cấu hình và dữ liệu người dùng nằm tại `%LOCALAPPDATA%\LumenShell`. Tiến trình guard của Smooth được giữ để khôi phục taskbar sau crash; chính sách phục hồi crash chưa được kiểm thử thủ công trên desktop thật.

Home panel có media/lyrics (lyrics bật riêng trong cài đặt), notification, timer/Pomodoro và stash clipboard. Mức dùng tài nguyên chưa được đo trên desktop; cách đo và bảng kết quả được ghi trong [`PERF.md`](PERF.md).

## CI và tải artifact

Workflow kiểm tra formatting, `cargo clippy`, `cargo test`, release build và CLI `--version`/`--help`, rồi upload `lumen.exe`:

```powershell
gh run watch
gh run download <run-id>
```

CI chạy trên `windows-latest`. Không cài Rust hoặc build tools trên máy cá nhân.

## Nguồn và ghi công

- Mã nền: Smooth, © Smooth contributors, GPL-3.0-only.
- `SMOOTH_UPSTREAM_README.md`, `SMOOTH_UPSTREAM_CONTRIBUTING.md` và `SMOOTH_CHANGELOG.md` lưu tài liệu nền tham khảo; số đo trong tài liệu Smooth không phải số đo của Lumen Shell.
- Xem `RESEARCH.md` về các nguồn tham khảo, rủi ro và kết quả thử build.
