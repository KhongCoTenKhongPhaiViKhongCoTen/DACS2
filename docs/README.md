# Online Judge — tài liệu thiết kế và triển khai

Bộ tài liệu này mô tả đề tài **Xây dựng nền tảng luyện tập và chấm bài lập trình trực tuyến**. Phân biệt tài liệu thiết kế mục tiêu với những gì đã có trong mã nguồn: backend Rust/Axum hiện phục vụ trang HTML/CSS/JavaScript và luồng đăng ký, đăng nhập cơ bản. Các phần bài tập, gửi bài, chấm C++17 và quyền quản trị trong thiết kế chưa mặc nhiên được xem là đã triển khai.

## Tài liệu

- [01-system-design.md](01-system-design.md): yêu cầu, kiến trúc và luồng nghiệp vụ mục tiêu.
- [02-data-model.sql](02-data-model.sql): ảnh chụp schema tham khảo; migration trong `rs_judge/migrations/` mới là nguồn ứng dụng thực thi.
- [03-openapi.yaml](03-openapi.yaml): hợp đồng API mục tiêu; kiểm tra router/handler trước khi dựa vào endpoint.
- [04-judge-security-operations.md](04-judge-security-operations.md): thiết kế bộ chấm, bảo mật và vận hành.
- [05-delivery-plan.md](05-delivery-plan.md): kế hoạch xây dựng và tiêu chí nghiệm thu.
- [06-backend-libraries.md](06-backend-libraries.md): thư viện backend được đề xuất.
- [07-database-tables.md](07-database-tables.md): vai trò bảng và sơ đồ dữ liệu.
- [08-agent-guide.md](08-agent-guide.md): cấu trúc mã thực tế, cách chạy, migration và quy tắc cập nhật.

Stack thiết kế dài hạn trong `01-system-design.md` có thể khác với phần đang chạy. Ví dụ, giao diện hiện tại là HTML/CSS/JavaScript tĩnh được Axum phục vụ; thư mục `frontend/` chưa phải ứng dụng React/TypeScript đang hoạt động.

Các giá trị trong tài liệu bảo mật là điểm khởi đầu cho đồ án học tập, chưa thay thế đánh giá bảo mật trước khi đưa lên Internet.
