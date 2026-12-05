# Backend rs_judge

Backend dùng Rust và Axum, cung cấp API kiểm tra trạng thái, đăng ký và đăng nhập.

## Chạy backend

Trong PowerShell tại thư mục này:

```powershell
cargo run
```

Server mặc định chạy tại `http://127.0.0.1:3000`. Cần cấu hình `DATABASE_URL` và `JWT_SECRET` trong `.env`.

## API hiện có

- `GET /health` kiểm tra kết nối database.
- `POST /api/v1/auth/register` tạo tài khoản học viên.
- `POST /api/v1/auth/login` xác minh mật khẩu và trả access token.

Giao diện TypeScript ở thư mục `../frontend`; cách chạy nằm trong `../frontend/README.md`.
