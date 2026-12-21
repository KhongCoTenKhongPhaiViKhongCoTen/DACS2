# Cẩm nang agent

Tài liệu này mô tả cách hiểu và thay đổi mã hiện có trong `project_2`. Đọc `../AGENTS.md` trước. Nếu tài liệu thiết kế khác với mã, hãy kiểm tra mã nguồn và ghi rõ khác biệt; không suy diễn tính năng dự kiến thành tính năng đã làm.

## Trạng thái hiện tại

Ứng dụng thử nghiệm dùng Rust 2024, Axum, Tokio và SQLx với MySQL. Backend phục vụ giao diện tĩnh; không cần Node.js. Hiện có:

- `GET /health` — kiểm tra kết nối cơ sở dữ liệu.
- Các route xác thực: đăng ký, đăng nhập, refresh, đăng xuất; xem/sửa hồ sơ, đổi mật khẩu và đăng xuất mọi thiết bị. Refresh token được lưu trong cookie HttpOnly; access token được giữ trong sessionStorage.
- `GET /api/v1/problems` — danh sách bài đã xuất bản, tìm kiếm, lọc độ khó/chủ đề và phân trang.
- `GET /api/v1/problems/{slug}` — nội dung bài đã xuất bản, giới hạn, chủ đề và ví dụ công khai.
- `GET/PUT /api/v1/problems/{slug}/code` — lấy/lưu bản nháp C++17 theo người dùng.
- `POST /api/v1/problems/{slug}/run` — chạy thử C++17 trong Docker sandbox với input gửi trực tiếp.
- `POST /api/v1/problems/{slug}/submit` — tạo submission và judge job trong cùng transaction, trả `202 Accepted`.
- `GET /api/v1/submissions/{id}` — poll trạng thái/kết quả và xem lại mã đã nộp; chỉ chủ sở hữu mới truy cập được.
- `GET /api/v1/problems/{slug}/submissions` — xem lịch sử nộp bài.
- `/api/v1/admin/problems` — editor/admin liệt kê và tạo bản nháp; `GET/PUT /{id}` đọc/cập nhật bài theo version (kèm `judge_mode`, `main.cpp`, `Solution.cpp` và bộ test tệp `.in`/`.out`); `DELETE /{id}` xóa bài chưa có lượt nộp; `/publish` kiểm tra ví dụ và test ẩn; `/archive` lưu trữ bài để giữ lịch sử nộp.
- `/admin/users` và `/api/v1/admin/users` — trang admin tìm kiếm/phân trang tài khoản, cập nhật vai trò hoặc trạng thái; API xác minh quyền admin, bảo vệ tài khoản gốc, không cho tự thay đổi tài khoản hoặc vô hiệu hóa admin cuối cùng.
- `GET /`, `/login`, `/register`, `/account`, `/problems/{slug}`, `/admin/problems` cùng tài nguyên tĩnh (`GET /problems` chuyển hướng về `/`).
- Trang biên tập có Monaco cho Markdown, cấu hình `Solution.cpp` / `main.cpp` và nạp test từ tệp `.in`/`.out`. Trang bài có Monaco C++17; hỗ trợ chạy thử, nộp bài dạng LeetCode và lưu nháp trên tài khoản.

Endpoint chạy thử vẫn gọi Docker trực tiếp từ API để hỗ trợ demo. Luồng nộp bài ghi submission và `judge_jobs` trong cùng transaction; worker trong tiến trình backend claim job và chấm nền, nhưng chưa tách thành process riêng cho production. Trang chủ kiểm tra phiên ở trình duyệt; kiểm tra đó không bảo vệ API. Quyền editor/admin được xác minh ở backend.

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
    │   │   ├── handlers/     # HTTP handler: auth, health, problems, web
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
4. Server đặt refresh token trong cookie HttpOnly; JavaScript giữ access token và thông tin phiên trong `sessionStorage` của tab rồi chuyển về `/`.
5. `home.js` chuyển người chưa có phiên về `/login`; đăng xuất xóa dữ liệu phiên trong tab.

Không ghi token, mật khẩu hoặc nội dung `.env` vào log. Không dùng `sessionStorage` như cơ chế phân quyền backend. Nếu đổi tên field JSON hay URL, cập nhật đồng bộ handler, JavaScript và tài liệu API.

## Cơ sở dữ liệu và migration

- Migration có thể tự chạy lúc khởi động thông qua `sqlx::migrate!("./migrations")` trong `rs_judge/src/main.rs`.
- `rs_judge/migrations/` là nguồn migration hiện tại, gồm schema, dữ liệu mẫu, test đã version hóa và test lưu bằng tệp. `docs/02-data-model.sql` là bản schema tham khảo, không phải tệp mà ứng dụng chạy.
- Sau khi migration đã được áp dụng, không sửa nội dung migration cũ. Tạo tệp migration có version mới cho thay đổi schema.
- Nếu SQLx báo `Dirty(1)`, `VersionMismatch(1)` hoặc migration dở dang, dừng việc sửa schema tự động. Kiểm tra trạng thái bảng và bản ghi `_sqlx_migrations`; sao lưu trước khi sửa dữ liệu migration. Không xóa DB/bảng/bản ghi để “chạy lại” nếu chưa được chủ dự án yêu cầu.
- Máy cá nhân có thể dùng MySQL không đặt mật khẩu nếu cấu hình MySQL của máy cho phép; đặt `DATABASE_URL` phù hợp trong `.env`. Không đưa URL đó lên Git.

## Chạy ứng dụng

Mở PowerShell tại `rs_judge/`:

```powershell
cargo run
```

Thiết lập `DATABASE_URL` và `JWT_SECRET` trong tệp `.env` cục bộ. Secret JWT cần tối thiểu 32 byte theo kiểm tra trong `state.rs`. Mặc định mở `http://127.0.0.1:8080`. Có thể đặt `LISTEN_ADDR` để đổi địa chỉ nghe. README của `rs_judge` là hướng dẫn chạy ngắn.

Khi chạy debug bằng `cargo run`, các trang HTML, CSS và JavaScript được đọc từ `rs_judge/static/` mỗi lần có request và gửi với `Cache-Control: no-store`. Sau khi sửa frontend, chỉ cần tải lại trang (nếu cần, nhấn `Ctrl+F5`); không cần khởi động lại backend. Bản release vẫn phục vụ nội dung đã nhúng khi build, nên cần build lại nếu thay đổi frontend.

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
