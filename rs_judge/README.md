# Giao diện thử đăng ký và đăng nhập

Giao diện HTML/CSS/JavaScript được server Axum phục vụ tại `/`. Không cần cài Node.js hay thư viện giao diện.

Mã giao diện được chia theo vai trò: `static/index.html` chứa cấu trúc trang, `static/css/auth.css` chứa kiểu dáng, `static/js/auth.js` xử lý tương tác và gọi API. Axum phục vụ CSS/JavaScript qua `/assets/auth.css` và `/assets/auth.js`.

## Chạy

Mở PowerShell tại thư mục `rs_judge` và chạy:

```powershell
cargo run
```

Sau khi server báo đang chạy, mở <http://127.0.0.1:3000> trên trình duyệt.

## Thử chức năng

- Chọn **Tạo tài khoản**, nhập email, tên hiển thị và mật khẩu từ 8 đến 128 ký tự.
- Sau khi đăng ký thành công, giao diện chuyển sang đăng nhập và điền sẵn email.
- Đăng nhập để xem thông tin tài khoản và access token do API trả về.
- Nút **Sao chép** sao chép token; **Xóa phiên đăng nhập** xóa token khỏi `sessionStorage` của tab hiện tại.
- Dấu trạng thái ở góc trên kiểm tra `/health`, bao gồm kết nối database.

API được gọi cùng origin với trang web nên không cần cấu hình CORS cho giao diện này.
