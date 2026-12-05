# rs_judge: backend và giao diện đăng nhập

Backend Rust/Axum phục vụ luôn trang HTML thử đăng ký và đăng nhập. Không cần cài Node.js.

## Chạy

Trong PowerShell tại thư mục này:

```powershell
cargo run
```

Mở `http://127.0.0.1:3000` trên trình duyệt. Cần cấu hình `DATABASE_URL` và `JWT_SECRET` trong `.env`.

## API

- `GET /health` kiểm tra kết nối database.
- `POST /api/v1/auth/register` tạo tài khoản học viên.
- `POST /api/v1/auth/login` xác minh mật khẩu và trả access token.

Trang HTML, CSS và JavaScript nằm trong thư mục `static/`.
