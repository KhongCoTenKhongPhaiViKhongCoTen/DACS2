# Hướng dẫn làm việc trong project_2

Đọc tệp này trước khi sửa mã. Tài liệu sản phẩm và thiết kế nằm trong `docs/`; hướng dẫn chi tiết cho agent nằm ở [`docs/08-agent-guide.md`](docs/08-agent-guide.md).

## Hiện trạng

- `rs_judge/` là ứng dụng Rust/Axum hiện chạy được, phục vụ API và giao diện HTML/CSS/JavaScript tĩnh.
- Luồng đang có: xác thực/tài khoản, danh sách và chi tiết bài tập công khai, trang biên tập bài cho editor/admin, Monaco editor cho Markdown/C++17; trang chủ yêu cầu phiên ở phía trình duyệt.
- `frontend/` hiện chưa có mã nguồn frontend riêng; giao diện đang ở `rs_judge/static/`.
- Bộ tài liệu mô tả mục tiêu Online Judge rộng hơn mã đã triển khai. Không mô tả các tính năng chưa tồn tại như đã hoàn thành.

## Quy tắc sửa đổi

1. Giữ tiếng Việt có dấu và lưu tệp văn bản bằng UTF-8.
2. Trước khi sửa, xem `git status` và đọc các tệp liên quan. Giữ nguyên mọi thay đổi chưa commit của người dùng; không khôi phục hoặc ghi đè chúng ngoài phạm vi yêu cầu.
3. Giữ cấu trúc theo module hiện tại; tránh dồn xử lý vào `main.rs` hoặc thêm thư viện nếu thư viện chuẩn hiện có đủ dùng.
4. Không đọc, in, ghi vào Git hoặc đưa secret từ `.env` vào tài liệu. Không đưa mật khẩu hay token thật vào ví dụ.
5. Migration đã chạy là lịch sử cơ sở dữ liệu. Không sửa migration cũ để đổi schema; tạo migration mới. Không xóa dữ liệu, bảng migration hoặc reset cơ sở dữ liệu khi chưa có yêu cầu rõ ràng.
6. Không giả định có quyền editor/admin chỉ vì giao diện ẩn nút. Quyền quan trọng phải được xác minh ở backend.
7. Chỉ chạy kiểm tra/test khi người dùng yêu cầu; nếu kiểm tra, nêu rõ lệnh và kết quả.
8. Với bài `judge_mode=leetcode`, ví dụ công khai và test phải dùng định dạng LeetCode dễ đọc (tham số có tên, mỗi tham số một dòng, mảng dạng `[...]`, đầu ra theo cấu trúc), không dùng stdin rút gọn kiểu `n position value`. `main.cpp` phải đọc đúng định dạng hiển thị và gọi `Solution`; giữ input/output của ví dụ và test nhất quán. Khi sửa bài có test theo định dạng cũ, giữ tương thích lịch sử hoặc chỉ cập nhật phiên bản hiện hành bằng migration mới.

## Lệnh phát triển

Trong PowerShell, vào `rs_judge/`, cấu hình `DATABASE_URL` và `JWT_SECRET` trong `.env`, rồi chạy `cargo run`. Mặc định server nghe tại `127.0.0.1:8080`; có thể đặt `LISTEN_ADDR`. Chi tiết và lưu ý migration ở `docs/08-agent-guide.md`.
