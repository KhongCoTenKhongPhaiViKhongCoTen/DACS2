# Thiết kế hệ thống Online Judge

**Phiên bản:** 1.1 – 10/12/2026

**Mục tiêu:** bản thiết kế làm hợp đồng để xây dựng MVP Đồ án Cơ sở 2.

## 1. Tổng quan và phạm vi

Nền tảng cho phép người học đăng ký, tìm bài, đọc đề, viết và nộp C++17, theo dõi tiến trình và xem kết quả. Quản trị viên/biên tập viên tạo bài, quản lý test và test riêng tư. Hệ thống gồm SPA, API, MySQL và worker chấm tách biệt. MVP chỉ cam kết C++17; Java/Python và chấm song song quy mô lớn là hướng mở rộng.

**Trong MVP:** tài khoản và phân quyền; danh sách/tìm kiếm/lọc bài; trang chi tiết; nộp bài; verdict và lịch sử; CRUD bài/test; kiểm tra điều kiện xuất bản; Docker sandbox không mạng, có giới hạn CPU/bộ nhớ/thời gian/output.

**Ngoài MVP:** contest, xếp hạng, thảo luận, lớp học, thanh toán, hỗ trợ nhiều ngôn ngữ production, chấm phân tán và chạy mã trực tiếp trong tiến trình API.

## 2. Tác nhân và quyền

| Tác nhân | Quyền chính |
|---|---|
| Khách | Xem bài đã xuất bản; đăng ký/đăng nhập |
| Người học | Nộp bài; xem bài nộp, mã nguồn và lịch sử của mình |
| Biên tập viên | Chức năng người học, tạo/sửa bài và test được phân công |
| Quản trị viên | Toàn quyền bài, test, vai trò và thao tác vận hành được phê duyệt |

Backend quyết định quyền, không tin vai trò do client gửi. Biên tập viên không được đọc bài nộp của người khác hay lấy test ẩn qua API. Thao tác quản trị nhạy cảm phải được ghi audit.

## 3. Yêu cầu chức năng

1. Tài khoản: email duy nhất; mật khẩu băm Argon2id; access token ngắn hạn; refresh token xoay vòng và thu hồi.
2. Bài tập: slug, tiêu đề, đề bài Markdown, mô tả input/output, ràng buộc, ví dụ, độ khó, giới hạn thời gian/bộ nhớ, trạng thái nháp/đã xuất bản/lưu trữ.
3. Test case: input/expected output, thứ tự, cờ ẩn, điểm. MySQL là nguồn dữ liệu chính của bộ test; worker đọc test từ DB theo đúng phiên bản bài. Nội dung test ẩn không bao giờ trả về cho người học.
4. Bài nộp: người dùng/bài/phiên bản, ngôn ngữ, mã nguồn, trạng thái, verdict, runtime/memory và thời điểm; mã nguồn bất biến sau khi nhận.
5. Bộ chấm: biên dịch một lần, chạy từng test trong sandbox; chuẩn hóa CRLF và khoảng trắng cuối dòng, không trim khoảng trắng bên trong dòng.
6. Kết quả: verdict tổng hợp theo lỗi đầu tiên trong thứ tự test; Accepted khi tất cả test đạt. Compilation Error không có kết quả từng test.
7. Quản trị: tạo nháp/xuất bản/lưu trữ; chỉ xuất bản khi đủ nội dung và test. Bài đã xuất bản cần version hóa hoặc sao chép khi thay đổi để giữ kết quả cũ.

## 4. Yêu cầu phi chức năng

- API JSON UTF-8, timestamp UTC, phân trang tối đa 100 (mặc định 20).
- Mục tiêu p95 API đọc dưới 500 ms khi không tính thời gian chấm (trên máy demo, không phải SLA).
- Nộp bài phản hồi 202 Accepted trong 1 giây; poll mỗi 2–3 giây, backoff tối đa 10 giây.
- Mã nguồn tối đa 64 KiB; đề bài 100 KiB; input/output mỗi test 1 MiB (cấu hình được).
- Log không ghi mật khẩu, JWT, mã nguồn hay test ẩn. Có migration, backup, readiness/liveness và metrics hàng đợi.

## 5. Kiến trúc

Trình duyệt HTML/CSS/JavaScript gọi HTTPS JSON API Rust/Axum. API dùng SQLx truy cập MySQL 8.4, ghi submission và hàng đợi judge_jobs trong cùng transaction. Bài, ví dụ và test chấm được quản lý trong MySQL; mỗi test gắn với phiên bản bài để worker chọn đúng bộ test cho submission. Worker đọc test từ MySQL, không đọc bộ test sản xuất từ tệp cấu hình trong mã nguồn. Worker Rust/Tokio claim job có lease, chuẩn bị workspace riêng và gọi Docker executor. Executor chạy container C++ dùng một lần, trả output và thống kê tài nguyên. Worker ghi verdict vào MySQL.

MVP dùng bảng judge_jobs làm hàng đợi để giảm thành phần; claim bằng transaction và lease, không giữ transaction khi biên dịch/chạy. API không biên dịch/chạy mã trong luồng nộp bài; endpoint chạy thử demo hiện là ngoại lệ tạm thời để kiểm tra nhanh mã C++17. Có thể thêm message broker mà không đổi API contract.

Trách nhiệm: Web xử lý routing, form và trạng thái; API xử lý xác thực, phân quyền, kiểm tra dữ liệu, rate limit, transaction và DTO; worker xử lý claim/retry/finalize idempotent; executor giới hạn tài nguyên và dọn workspace; MySQL là nguồn dữ liệu chính. Refresh token được đặt bằng cookie HttpOnly, Secure, SameSite=Strict; access token ngắn hạn được giữ trong sessionStorage của tab.

## 6. Luồng nộp và chấm

1. Người học gửi mã nguồn C++17 đến POST /api/v1/problems/{id}/submissions.
2. API xác thực, phân quyền, kiểm tra kích thước và trạng thái bài.
3. API ghi submission và judge job trong cùng transaction; trả 202 cùng ID.
4. Worker claim job bằng lease, biên dịch trong sandbox.
5. Nếu biên dịch thành công, worker chạy từng test và so sánh output.
6. Worker ghi verdict cuối idempotent; giao diện poll GET /api/v1/submissions/{id}.

Nếu ghi job lỗi thì rollback submission. Lease hết hạn được claim lại; finalize có điều kiện trạng thái để tránh ghi đè. Worker retry lỗi hạ tầng có giới hạn, không retry lỗi mã nguồn.

Trạng thái: Queued → Running → Finished(verdict) hoặc Cancelled. Verdict gồm Accepted, Wrong Answer, Compilation Error, Runtime Error, Time Limit Exceeded, Memory Limit Exceeded, Output Limit Exceeded, System Error và Cancelled. Lỗi hệ thống phải phân biệt với lỗi bài làm.

## 7. Mô hình dữ liệu và API

Entity chính trong 02-data-model.sql: users, problems, problem_examples, problem_tags, test_cases, submissions, submission_test_results, judge_jobs, refresh_tokens, audit_logs. Khóa ngoại/index phục vụ tính duy nhất, tra bài, lịch sử và polling. Không cascade xóa submission/audit. Test ẩn chỉ được worker và dịch vụ quản trị cần quyền truy cập; API dành cho người học chỉ trả ví dụ công khai, tuyệt đối không trả expected_output của test ẩn. Khi xuất bản/sửa bài, phải giữ phiên bản bộ test gắn với phiên bản bài để submission cũ được chấm đúng dữ liệu đã nhận.

Hợp đồng ở 03-openapi.yaml; prefix /api/v1, bearer JWT, lỗi chung có code, message, request_id và details tùy chọn. Endpoint gồm /auth/*, /me, GET /problems, GET /problems/{slug}, POST /problems/{id}/submissions, /submissions/{id}, /me/submissions, /admin/problems*. Mã HTTP: 200 đọc/cập nhật; 201 tạo; 202 đưa vào hàng đợi; 204 đăng xuất/xóa; 400 dữ liệu sai; 401 xác thực; 403 vai trò/quyền sở hữu; 404 không tìm thấy; 409 xung đột; 413 quá cỡ; 429 giới hạn tốc độ.

## 8. Giao diện

- Danh sách bài: tìm kiếm, lọc độ khó/tag, tên/độ khó/số lượt đạt, phân trang; trạng thái loading/empty/error.
- Chi tiết: breadcrumb, tag, đề, input/output, ràng buộc, ví dụ, giới hạn; editor cạnh đề trên desktop, chuyển tab trên mobile.
- Editor: vùng mã đơn cách, ngôn ngữ C++17, đếm byte, trạng thái đang gửi, lỗi rõ ràng.
- Kết quả: badge verdict, ID, ngôn ngữ, thời điểm, runtime/memory; chi tiết chỉ hiện test công khai; không hiện stderr của test ẩn.
- Lịch sử: verdict/bài/ngôn ngữ/ngày, lọc và phân trang; mã nguồn chỉ chủ sở hữu và vai trò được duyệt xem.
- Quản trị: trạng thái nháp/đã xuất bản, xem trước Markdown đã sanitize, nội dung/giới hạn, bảng test và cờ ẩn; kiểm tra trước xuất bản.
- Hỗ trợ bàn phím, focus rõ, nhãn dễ hiểu, không chỉ dùng màu để biểu thị verdict; responsive từ 360 px.

## 9. Kiểm tra dữ liệu và quan sát

- Email chuẩn hóa chữ thường và duy nhất; mật khẩu tối thiểu 12 ký tự, tối đa 128 byte.
- Slug theo mẫu [a-z0-9-], dài 3–80; sanitize Markdown. Source 1–65536 byte; chỉ C++17; không nhận compiler flags/tên file từ user.
- Thời gian 100–5000 ms, bộ nhớ 32–512 MiB; bài xuất bản phải có đề, mô tả input/output, ít nhất một test và slug duy nhất.
- Structured logs có request_id/submission_id/job_id/duration/verdict, loại PII/source/test. Metrics API latency/errors, DB pool, queue depth/age, job retry, compile/run duration, container failure.
- Readiness kiểm tra DB; secrets qua secret store/environment inject; migrations được review, có backup và thử khôi phục.

## 10. Thư viện backend tối thiểu

Để MVP dễ cài đặt và bảo trì, backend chỉ dùng các crate trực tiếp phục vụ API, MySQL, xác thực và log. Dependency đã được khai báo trong rs_judge/Cargo.toml; giải thích từng crate nằm trong 06-backend-libraries.md.

Các middleware HTTP ban đầu chỉ bật CORS và tracing từ tower-http. Cấu hình CORS theo allowlist frontend. Có thể dùng giới hạn body sẵn có của Axum và biến môi trường, chưa cần thêm crate cho config, validation, UUID hay rate-limit. Hàng đợi chấm dùng MySQL; chưa cần Redis/message broker.

