# Chức năng các bảng trong cơ sở dữ liệu

Tài liệu này giải thích vai trò của từng bảng trong thiết kế cơ sở dữ liệu cho nền tảng luyện tập và chấm bài lập trình trực tuyến.

## Sơ đồ quan hệ

~~~mermaid
erDiagram
    USERS ||--o{ PROBLEMS : "tạo"
    USERS ||--o{ SUBMISSIONS : "gửi"
    USERS ||--o{ PROBLEM_CODE_DRAFTS : "lưu bản nháp"
    USERS ||--o{ REFRESH_TOKENS : "sở hữu"
    USERS o|--o{ AUDIT_LOGS : "thực hiện"

    PROBLEMS ||--o{ PROBLEM_EXAMPLES : "có ví dụ"
    PROBLEMS ||--o{ PROBLEM_TAGS : "được gắn nhãn"
    PROBLEMS ||--o{ PROBLEM_CODE_DRAFTS : "có bản nháp code"
    PROBLEMS ||--o{ TEST_CASES : "có bộ test"
    PROBLEMS ||--o{ SUBMISSIONS : "nhận bài nộp"

    SUBMISSIONS ||--o{ SUBMISSION_TEST_RESULTS : "có kết quả test"
    SUBMISSIONS ||--o| JUDGE_JOBS : "được đưa vào hàng đợi"

    USERS {
        bigint id PK
        varchar email UK
        varchar password_hash
        enum role
        enum status
    }

    PROBLEMS {
        bigint id PK
        bigint owner_id FK
        varchar slug UK
        varchar title
        enum difficulty
        enum status
        int version
    }

    PROBLEM_EXAMPLES {
        bigint id PK
        bigint problem_id FK
        smallint ordinal
        text input_text
        text output_text
    }

    PROBLEM_TAGS {
        bigint problem_id PK, FK
        varchar tag PK
    }

    PROBLEM_CODE_DRAFTS {
        bigint user_id PK, FK
        bigint problem_id PK, FK
        text source_code
    }

    TEST_CASES {
        bigint id PK
        bigint problem_id FK
        int problem_version
        smallint ordinal
        text input_text
        text expected_output
        boolean is_hidden
    }

    SUBMISSIONS {
        bigint id PK
        bigint user_id FK
        bigint problem_id FK
        int problem_version
        text source_code
        enum status
        enum verdict
    }

    SUBMISSION_TEST_RESULTS {
        bigint id PK
        bigint submission_id FK
        smallint ordinal
        enum verdict
        int runtime_ms
        int memory_kb
    }

    JUDGE_JOBS {
        bigint id PK
        bigint submission_id FK, UK
        enum state
        int attempts
        datetime lease_until
    }

    REFRESH_TOKENS {
        bigint id PK
        bigint user_id FK
        binary token_hash UK
        binary family_id
        datetime expires_at
        datetime revoked_at
    }

    AUDIT_LOGS {
        bigint id PK
        bigint actor_user_id FK
        varchar action
        varchar entity_type
        bigint entity_id
        datetime created_at
    }
~~~

## Bảng và công dụng

| Bảng | Công dụng | Ví dụ dữ liệu |
|---|---|---|
| users | Lưu tài khoản, mật khẩu đã băm, vai trò và trạng thái tài khoản. Vai trò gồm learner, editor, admin. | Email, tên hiển thị, password_hash, role |
| problems | Lưu bài tập: đề bài, độ khó, giới hạn thời gian/bộ nhớ, chủ sở hữu và trạng thái xuất bản. | Bài “Tổng hai số”, giới hạn 1000 ms, trạng thái published |
| problem_examples | Lưu ví dụ input/output công khai được hiển thị cùng đề bài. | Input 2 3, output 5 |
| problem_tags | Liên kết bài tập với các nhãn chủ đề để lọc và tìm kiếm. Mỗi cặp bài-nhãn là duy nhất. | Bài 12 có nhãn mảng |
| problem_code_drafts | Lưu bản nháp C++17 theo từng người dùng và bài tập để lấy lại khi mở trang giải bài. Đây không phải bài nộp chính thức. | Source C++17 đang soạn của user 7 cho bài 12 |
| test_cases | Nguồn dữ liệu chính của bộ chấm: lưu input, output mong đợi, phiên bản bài, thứ tự, điểm và cờ ẩn. Worker đọc theo cặp bài/phiên bản; API học viên không được trả test ẩn hoặc output mong đợi. | Input kiểm thử, đáp án mong đợi, cờ ẩn |
| submissions | Lưu mỗi lần người học nộp mã nguồn, cùng bài tập, phiên bản đề, ngôn ngữ, trạng thái và verdict tổng hợp. | Source C++17, queued, accepted |
| submission_test_results | Lưu kết quả chạy từng test cho một submission, gồm verdict và số liệu thời gian/bộ nhớ. Không lưu nội dung test ẩn trong bảng này. | Test số 2 trả wrong_answer, chạy 14 ms |
| judge_jobs | Theo dõi công việc chờ worker xử lý: trạng thái queue, số lần thử, lease và lỗi hạ tầng gần nhất. Mỗi submission có tối đa một job. | Job queued, đang được worker giữ lease |
| refresh_tokens | Quản lý refresh token đã lưu dưới dạng hash, quan hệ xoay vòng, thời hạn và thời điểm thu hồi. Không lưu token gốc. | Hash token và ngày hết hạn |
| audit_logs | Ghi lịch sử thao tác quan trọng để truy vết thay đổi do quản trị viên hoặc biên tập viên thực hiện. | Ai đã sửa bài/test hoặc đổi vai trò, thời điểm nào |

## Cách các bảng phối hợp

1. Người học và biên tập viên có tài khoản trong users.
2. Biên tập viên tạo bài trong problems, bổ sung ví dụ, nhãn và test ở các bảng liên quan.
3. Khi người học nộp mã nguồn, hệ thống tạo bản ghi submissions và một judge_jobs.
4. Worker lấy đúng phiên bản test từ MySQL (`test_cases`), chạy mã nguồn rồi lưu kết quả từng test ở `submission_test_results`. Bộ test không nằm trong tệp cấu hình của ứng dụng.
5. Worker cập nhật verdict tổng hợp trên submissions; giao diện đọc bản ghi này để hiển thị lịch sử.
6. Các thay đổi quản trị được ghi ở audit_logs; phiên đăng nhập có thể được quản lý qua refresh_tokens.

## Phạm vi triển khai

Schema mục tiêu được mô tả trong migration tại `rs_judge/migrations/`; tài liệu schema này không đồng nghĩa mọi luồng đã có trong ứng dụng. Đối chiếu `docs/08-agent-guide.md` và mã nguồn trước khi khẳng định tính năng CRUD test, gửi bài hoặc worker đã hoàn tất. Thiết kế worker cần phiên bản hóa bộ test để mỗi submission luôn được chấm trên đúng dữ liệu của phiên bản bài đã nộp.
