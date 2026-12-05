# Thư viện backend tối thiểu

Backend MVP giữ số dependency trực tiếp ở mức cần thiết cho API, MySQL, đăng nhập và log.

| Crate | Dùng để |
|---|---|
| axum | Định tuyến và xử lý HTTP API |
| tokio | Chạy tác vụ bất đồng bộ |
| tower-http | Chỉ bật CORS và HTTP tracing ban đầu |
| dotenvy | Nạp file .env khi chạy local |
| serde, serde_json | Đọc/ghi JSON |
| sqlx | Kết nối MySQL, query và migration |
| chrono | Biểu diễn thời gian UTC qua SQLx |
| argon2 | Băm mật khẩu với Argon2id |
| jsonwebtoken | Tạo và xác minh access JWT |
| tracing, tracing-subscriber | Log và chẩn đoán request |
| anyhow, thiserror | Xử lý lỗi ở tầng ứng dụng và domain |

Cargo.toml trong thư mục rs_judge là cấu hình đang dùng. Không cần thêm UUID, thư viện config riêng, validator, Redis, broker hay middleware giới hạn tốc độ cho bản MVP đầu tiên. Có thể dùng kiểu ID BIGINT trong MySQL, đọc cấu hình bằng biến môi trường và giới hạn kích thước body bằng extractor của Axum.

Chỉ bật tính năng CORS và tracing của tower-http. CORS cần allowlist origin của frontend khi triển khai. Thêm middleware khác khi có yêu cầu cụ thể.

Cargo.lock chưa thể sinh lại trong môi trường hiện tại vì không truy cập được crates.io. Khi có mạng, chạy cargo generate-lockfile tại rs_judge rồi commit lockfile cùng Cargo.toml.
