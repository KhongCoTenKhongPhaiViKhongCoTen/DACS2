# Online Judge – Bộ thiết kế hệ thống

Bộ tài liệu cho đề tài **Xây dựng nền tảng luyện tập và chấm bài lập trình trực tuyến**. Phạm vi MVP gồm người học, biên tập viên/quản trị viên, bài tập, test ẩn, bài nộp C++17 và lịch sử kết quả. Bộ chấm là nguyên mẫu học tập, không phải dịch vụ production.

## Tệp trong bộ

- 01-system-design.md: yêu cầu, kiến trúc, luồng nghiệp vụ và giao diện.
- 02-data-model.sql: lược đồ MySQL 8.4.
- 03-openapi.yaml: hợp đồng REST API OpenAPI 3.1.
- 04-judge-security-operations.md: bộ chấm Docker, bảo mật và vận hành.
- 05-delivery-plan.md: thứ tự xây dựng và tiêu chí nghiệm thu.
- 06-backend-libraries.md: thư viện Rust backend đề xuất.
- 07-database-tables.md: chức năng của từng bảng và sơ đồ quan hệ dữ liệu.

Stack mục tiêu: React + TypeScript; Rust + Axum + Tokio + Serde; SQLx + MySQL; JWT và Argon2id; Docker/g++ cho C++17. API JSON có phiên bản /api/v1.

Đây là tài liệu thiết kế, chưa bao gồm mã nguồn ứng dụng. Không có secret, tài khoản mẫu hoặc image/container dựng sẵn. Các giới hạn tài nguyên là giá trị khởi đầu, cần hiệu chỉnh bằng đo đạc trên máy chạy.
