# rustn8n — n8n Desktop Manager

Rustn8n là ứng dụng desktop quản lý n8n, viết bằng Rust + Tauri 2. Cho phép chạy n8n trên localhost, kiểm soát server từ giao diện desktop, và truy cập n8n editor ngay trong app.

## Tính năng

- **Start n8n** — Khởi động n8n runtime (Node.js) chạy trên localhost
- **Stop n8n** — Dừng n8n runtime
- **Server status** — Hiển thị trạng thái server (port, CPU, RAM ước tính)
- **Mở n8n Editor** — Mở n8n editor trong cửa sổ app (không cần trình duyệt ngoài), hoặc mở trong cùng app qua WebView
- **Cài đặt** — Cấu hình cổng, đường dẫn node.exe, thư mục dữ liệu

## Cài đặt

Tải file `rustn8n_1.0.0_x64-setup.exe` từ [GitHub Releases](../../releases) hoặc từ link tải trực tiếp.

Chạy file Setup.exe để cài đặt vào Windows:
1. Chạy `rustn8n_1.0.0_x64-setup.exe`
2. Chọn đường dẫn cài đặt (mặc định: `C:\Program Files\rustn8n`)
3. Hoàn tất, trên desktop sẽ có shortcut `rustn8n`

## Sử dụng

1. Mở rustn8n từ shortcut hoặc Start Menu
2. Nhấn **Start n8n** để khởi động server
3. Nhấn **Mở n8n Editor** để mở n8n editor trong app
4. Nhấn **Stop n8n** để dừng server

Đang chạy: n8n trên `localhost:5678` (cổng mặc định, có thể đổi trong Cài đặt).

## Yêu cầu

- Windows 10 trở lên (x64)
- WebView2 runtime (tự động cài khi chạy app nếu chưa có)
- Không cần cài Node.js riêng — app bundling sẵn node.exe

## Liên hệ

- Facebook: <https://www.facebook.com/tralaledo.cs>

## Lưu ý

Hiện tại app chạy placeholder (HTTP server đơn giản) để kiểm tra luồng quản lý. n8n thật sẽ được thêm trong bản cập nhật sau.
