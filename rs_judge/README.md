# rs_judge: backend và giao diện AlgoHub

Backend Rust/Axum phục vụ giao diện tĩnh, xác thực tài khoản và danh mục bài tập công khai. Không cần cài Node.js.

## Chạy

Trong PowerShell tại thư mục này:

```powershell
cargo run
```

Mở `http://127.0.0.1:8080` trên trình duyệt. Trang chủ sẽ đưa bạn tới login nếu chưa có phiên đăng nhập. Cần cấu hình `DATABASE_URL` và `JWT_SECRET` trong `.env`.

## API

- `GET /health` kiểm tra kết nối database.
- `POST /api/v1/auth/register` tạo tài khoản học viên.
- `POST /api/v1/auth/login` xác minh mật khẩu, trả access token và đặt refresh token trong cookie HttpOnly.
- `POST /api/v1/auth/refresh` xoay refresh cookie và trả access token mới.
- `POST /api/v1/auth/logout` thu hồi refresh cookie và xóa cookie phía trình duyệt.
- `GET /api/v1/problems` trả danh sách bài đã xuất bản, có tìm kiếm, lọc và phân trang.
- `GET /api/v1/problems/{slug}` trả nội dung và ví dụ công khai của bài.
- `GET/PUT /api/v1/problems/{slug}/code` lấy/lưu bản nháp C++17 của người dùng.
- `POST /api/v1/problems/{slug}/run` chạy thử mã C++17 trong Docker sandbox.
- `/api/v1/problems/{slug}/submit` tạo submission và judge job trong một transaction, trả `202 Accepted`.
- `/api/v1/submissions/{id}` cho chủ submission poll trạng thái và kết quả; dữ liệu test ẩn được che.
- `/api/v1/admin/problems` hỗ trợ editor/admin liệt kê, tạo, cập nhật, xuất bản và lưu trữ bài.

`/login` là trang đăng nhập, `/register` là trang tạo tài khoản, `/problems` là danh mục và trang giải bài. `/admin/problems` là trang quản lý dành cho editor/admin. Monaco Editor được tải từ jsDelivr; cần kết nối Internet để dùng Monaco. Worker chấm bài chạy trong cùng tiến trình backend hiện tại và claim job qua bảng `judge_jobs`; endpoint chạy thử vẫn có thể gọi Docker trực tiếp để kiểm tra nhanh. Khi triển khai production, worker và quyền Docker nên được tách khỏi API.
