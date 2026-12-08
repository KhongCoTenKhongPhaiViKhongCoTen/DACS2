# Cẩm nang agent

Tài liệu này mô tả cách hiểu và thay đổi mã hiện có trong `project_2`. Đọc `../AGENTS.md` trước. Nếu tài liệu thiết kế khác với mã, hãy kiểm tra mã nguồn và ghi rõ khác biệt; không suy diễn tính năng dự kiến thành tính năng đã làm.

## Trạng thái hiện tại

Ứng dụng thử nghiệm dùng Rust 2024, Axum, Tokio và SQLx với MySQL. Backend phục vụ luôn giao diện tĩnh; không cần Node.js để chạy luồng đăng nhập. Đã có:

- `GET /health` — kiểm tra kết nối cơ sở dữ liệu.
- `POST /api/v1/auth/register` — đăng ký tài khoản vai trò `learner`.
- `POST /api/v1/auth/login` — kiểm tra thông tin đăng nhập và cấp access token.
- `GET /`, `/login`, `/register` cùng các tài nguyên HTML/CSS/JS.

Chưa nên xem các phần bài tập, nộp bài, chấm code, refresh token, phân quyền đầy đủ hay nhật ký kiểm toán trong thiết kế là đã được triển khai. Trang chủ hiện kiểm tra phiên ở trình duyệt; kiểm tra đó không bảo vệ API. Mọi API cần bảo vệ phải xác minh token và quyền ở backend.

## Cấu trúc mã

```text
project_2/
├── AGENTS.md
├── docs/                 # Tài liệu thiết kế và hướng dẫn
├── frontend/             # Chưa phải frontend đang được backend phục vụ
└── rs_judge/
    ├── migrations/       # SQL migration của SQLx
    ├── src/
    │   ├── main.rs       # Đọc cấu hình, kết nối DB, chạy migration, ghép router
    │   ├── state.rs      # Trạng thái dùng chung (DB, cấu hình token)
    │   ├── handlers.rs   # Khai báo module handler
    │   ├── handlers/     # HTTP handler: auth, health, web
    │   ├── models.rs     # Khai báo module model
    │   ├── models/       # Kiểu dữ liệu request/response
    │   ├── services.rs   # Khai báo module nghiệp vụ
    │   └── services/     # Dịch vụ, hiện có xử lý token
    └── static/           # Trang HTML, CSS, JavaScript
```

Đặt route/ghép router trong `main.rs`; HTTP parsing và response trong handler; nghiệp vụ dùng chung trong service; kiểu dữ liệu trong model. Khi tính năng lớn dần, mở module riêng thay vì nhồi thêm logic vào `main.rs`.

## Luồng đăng nhập hiện tại

1. Trình duyệt tải `/login` hoặc `/register`; Axum trả tệp tương ứng trong `static/`.
2. JavaScript gửi JSON tới `/api/v1/auth/login` hoặc `/api/v1/auth/register`.
3. Handler xác thực dữ liệu và làm việc với MySQL; đăng nhập tạo access token.
4. JavaScript lưu thông tin phiên trong `sessionStorage` của tab và chuyển về `/`.
5. `home.js` chuyển người chưa có phiên về `/login`; đăng xuất xóa dữ liệu phiên trong tab.

Không ghi token, mật khẩu hoặc nội dung `.env` vào log. Không dùng `sessionStorage` như cơ chế phân quyền backend. Nếu đổi tên field JSON hay URL, cập nhật đồng bộ handler, JavaScript và tài liệu API.

## Cơ sở dữ liệu và migration

- Migration có thể tự chạy lúc khởi động thông qua `sqlx::migrate!("./migrations")` trong `rs_judge/src/main.rs`.
- `rs_judge/migrations/0001_create_db.sql` là migration hiện tại. `docs/02-data-model.sql` là bản tham khảo, không phải tệp mà ứng dụng chạy.
- Sau khi migration đã được áp dụng, không sửa nội dung migration cũ. Tạo tệp migration có version mới cho thay đổi schema.
- Nếu SQLx báo `Dirty(1)`, `VersionMismatch(1)` hoặc migration dở dang, dừng việc sửa schema tự động. Kiểm tra trạng thái bảng và bản ghi `_sqlx_migrations`; sao lưu trước khi sửa dữ liệu migration. Không xóa DB/bảng/bản ghi để “chạy lại” nếu chưa được chủ dự án yêu cầu.
- Máy cá nhân có thể dùng MySQL không đặt mật khẩu nếu cấu hình MySQL của máy cho phép; đặt `DATABASE_URL` phù hợp trong `.env`. Không đưa URL đó lên Git.

## Chạy ứng dụng

Mở PowerShell tại `rs_judge/`:

```powershell
cargo run
```

Thiết lập `DATABASE_URL` và `JWT_SECRET` trong tệp `.env` cục bộ. Secret JWT cần tối thiểu 32 byte theo kiểm tra trong `main.rs`. Mặc định mở `http://127.0.0.1:3000`. Có thể đặt `LISTEN_ADDR` để đổi địa chỉ nghe. README của `rs_judge` là hướng dẫn chạy ngắn.

Không chép `.env` vào tài liệu, kết quả lệnh, ảnh chụp hoặc commit. Khi cung cấp hướng dẫn, dùng giá trị giả như `CHANGE_ME`.

## Bản đồ tài liệu

- `01-system-design.md`: yêu cầu và kiến trúc mục tiêu.
- `02-data-model.sql`: bản tham khảo schema hiện có, đối chiếu với migration.
- `03-openapi.yaml`: hợp đồng API mục tiêu; kiểm tra mã trước khi dựa vào endpoint trong đó.
- `04-judge-security-operations.md`: thiết kế an toàn/vận hành cho bộ chấm.
- `05-delivery-plan.md`: kế hoạch xây dựng.
- `06-backend-libraries.md`: thư viện được đề xuất, không đồng nghĩa tất cả đã tích hợp.
- `07-database-tables.md`: giải thích bảng theo mô hình thiết kế.
- `08-agent-guide.md`: hướng dẫn làm việc và trạng thái thực tế.

## Quy trình cho thay đổi tiếp theo

1. Xem `git status --short`; giữ các thay đổi chưa commit.
2. Tìm route, handler, model, service và giao diện liên quan trước khi sửa.
3. Xác định luồng từ trình duyệt/API đến database, cập nhật tài liệu nếu hành vi thay đổi.
4. Với schema, thêm migration mới và ghi rõ hướng dẫn áp dụng/ảnh hưởng dữ liệu.
5. Chỉ chạy kiểm tra khi người dùng yêu cầu; báo chính xác điều đã chạy và kết quả. Không nói “đã test” nếu chưa chạy.
