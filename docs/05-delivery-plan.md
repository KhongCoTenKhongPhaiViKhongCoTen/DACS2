# Kế hoạch triển khai và tiêu chí nghiệm thu

## Thứ tự xây dựng

| Giai đoạn | Đầu ra | Phụ thuộc |
|---|---|---|
| Nền tảng | Repo, migration, config, log, health, compile/lint CI | – |
| Identity | Register/login/refresh/logout, role middleware | Nền tảng |
| Bài tập | List/detail, admin draft CRUD, examples/tags | Identity |
| Quản lý test | CRUD test ẩn, kiểm tra điều kiện xuất bản | Bài tập |
| Bộ chấm | SQL job lease, worker, C++17 compile/run, verdict | Schema, Docker host |
| Giao diện người học | Auth, list/detail/editor/status/history | API contract |
| Giao diện quản trị | Trình sửa bài/test, preview, publish | Author API |
| Hardening | Limits, retention, metrics, restore, docs/report | Luồng chính |

## Tiêu chí nghiệm thu MVP

- Người học đăng ký/đăng nhập; không thể tự nâng role qua request.
- Khách chỉ xem bài đã xuất bản; draft và test ẩn không lộ qua API.
- Biên tập viên tạo draft, thêm test và xuất bản sau khi validation đạt; slug trùng bị từ chối.
- Submission và queue ghi atomically, trả 202; user khác không đọc được source/chi tiết.
- Judge phân biệt Accepted, Wrong Answer, Compilation Error, Runtime Error, Time Limit Exceeded; lỗi hạ tầng không nhầm với lỗi người dùng.
- Container không mạng, bị kill khi vượt giới hạn và được dọn khi lỗi lẫn thành công.
- History phân trang; polling đến trạng thái cuối; không lộ test ẩn.
- Migration chạy trên MySQL 8.4 sạch; log không có token/source/hidden input.
- Giao diện responsive; form có lỗi rõ ràng và hỗ trợ bàn phím.

## Đóng gói đồ án

- Local: MySQL và Docker host; file .env được ignore; worker chạy trên Linux VM/host có Docker.
- Demo: frontend static, API/worker tách biệt; DB private; HTTPS; image digest pin.
- Không commit secrets, JWT key, data dump hoặc credential.

## Mở rộng sau MVP

Adapter Python/Java; message broker; SSE/WebSocket; điểm theo test; lời giải mẫu; contest; analytics. Mỗi phần mở rộng cần cập nhật threat model, schema/API và tiêu chí nghiệm thu.
