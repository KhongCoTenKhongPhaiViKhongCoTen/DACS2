# rs_judge: backend và giao diện đăng nhập

Backend Rust/Axum phục vụ luôn trang HTML thử đăng ký và đăng nhập. Không cần cài Node.js.

## Chạy

Trong PowerShell tại thư mục này:

```powershell
cargo run
```

Mở `http://127.0.0.1:3000` trên trình duyệt. Trang chủ sẽ đưa bạn tới login nếu chưa có phiên đăng nhập. Cần cấu hình `DATABASE_URL` và `JWT_SECRET` trong `.env`.

## API

- `GET /health` kiểm tra kết nối database.
- `POST /api/v1/auth/register` tạo tài khoản học viên.
- `POST /api/v1/auth/login` xác minh mật khẩu và trả access token.

`/login` là trang đăng nhập, `/register` là trang tạo tài khoản. Đăng nhập thành công sẽ chuyển đến `/`; thông tin phiên được giữ trong tab hiện tại. Các trang HTML, CSS và JavaScript nằm trong thư mục `static/`.
