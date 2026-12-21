# BÁO CÁO ĐỒ ÁN CƠ SỞ 2

## XÂY DỰNG NỀN TẢNG LUYỆN TẬP VÀ CHẤM BÀI LẬP TRÌNH TRỰC TUYẾN

> **Thông tin cần điền trước khi nộp**
>
> - Trường/Khoa: `[Tên trường và khoa]`
> - Sinh viên thực hiện: `[Họ và tên]`
> - Mã sinh viên: `[Mã sinh viên]`
> - Lớp: `[Lớp]`
> - Giảng viên hướng dẫn: `[Học hàm/học vị và họ tên]`
> - Địa điểm, thời gian: `[Địa điểm, tháng/năm]`

---

## Lời cảm ơn

Em xin chân thành cảm ơn giảng viên hướng dẫn đã định hướng đề tài, góp ý về
phân tích hệ thống và hỗ trợ em trong quá trình xây dựng sản phẩm. Những kiến
thức được học trong chương trình đào tạo là nền tảng để em khảo sát yêu cầu,
thiết kế cơ sở dữ liệu và triển khai ứng dụng.

Do thời gian và kinh nghiệm thực hiện còn hạn chế, báo cáo và sản phẩm có thể
còn thiếu sót. Em mong nhận được nhận xét, góp ý của giảng viên để tiếp tục
hoàn thiện kiến thức và hệ thống.

## Nhận xét của giảng viên hướng dẫn

........................................................................................................

........................................................................................................

........................................................................................................

........................................................................................................

## Tóm tắt

Đề tài xây dựng một nền tảng web hỗ trợ người học luyện tập bài tập lập trình
và nhận kết quả chấm tự động. Người dùng có thể đăng ký, đăng nhập, duyệt danh
sách bài đã xuất bản, xem nội dung bài, soạn mã C++17, chạy thử với dữ liệu tự
chọn và nộp bài. Hệ thống lưu lịch sử nộp và hiển thị trạng thái, verdict cùng
thông tin kết quả được phép công khai.

Ứng dụng được triển khai theo mô hình backend Rust/Axum phục vụ giao diện
HTML/CSS/JavaScript tĩnh và API JSON. MySQL lưu tài khoản, bài tập, ví dụ, test,
bài nộp và công việc chấm. Worker chạy trong tiến trình backend lấy công việc
từ cơ sở dữ liệu và sử dụng Docker để biên dịch, thực thi mã trong môi trường
giới hạn tài nguyên. Hệ thống có giao diện biên tập bài cho editor/admin và
trang quản trị tài khoản dành cho admin.

**Từ khóa:** Online Judge, Rust, Axum, MySQL, C++17, Docker, bài tập lập trình.

## Mục lục

- [Mở đầu](#mở-đầu)
- [Chương 1. Tổng quan đề tài](#chương-1-tổng-quan-đề-tài)
- [Chương 2. Công nghệ sử dụng](#chương-2-công-nghệ-sử-dụng)
- [Chương 3. Phân tích và thiết kế hệ thống](#chương-3-phân-tích-và-thiết-kế-hệ-thống)
- [Chương 4. Kết quả xây dựng](#chương-4-kết-quả-xây-dựng)
- [Kết luận và hướng phát triển](#kết-luận-và-hướng-phát-triển)
- [Tài liệu tham khảo](#tài-liệu-tham-khảo)

## Danh mục hình

1. Sơ đồ phân rã chức năng
2. Sơ đồ ca sử dụng
3. Kiến trúc triển khai
4. Mô hình dữ liệu
5. Biểu đồ lớp khái niệm
6. Hoạt động đăng nhập
7. Hoạt động nộp và chấm bài
8. Tuần tự nộp bài
9. Giao diện các trang của hệ thống

---

# Mở đầu

## 1. Lý do chọn đề tài

Các bài tập lập trình thường được giao và đánh giá thông qua nhiều bước: người
học đọc đề, chuẩn bị chương trình, biên dịch, chạy với dữ liệu kiểm thử và gửi
bài để nhận kết quả. Khi các bước này được thực hiện rời rạc, người học khó
theo dõi lịch sử và người quản lý khó duy trì đề bài cùng bộ kiểm thử thống
nhất.

Đề tài lựa chọn xây dựng một website luyện tập và chấm bài lập trình nhằm tích
hợp các thao tác trên vào một ứng dụng. Phạm vi đồ án tập trung vào C++17, quản
lý bài tập, tài khoản và luồng chấm tự động ở quy mô thử nghiệm.

## 2. Mục tiêu

- Khảo sát và mô hình hóa các chức năng cốt lõi của một hệ thống luyện tập lập
  trình.
- Xây dựng giao diện web cho người học, editor và admin.
- Xây dựng API có xác thực, phân quyền và truy cập cơ sở dữ liệu.
- Tổ chức luồng nộp bài nền, lưu trạng thái và trả kết quả chấm.
- Thực thi mã người dùng trong Docker với các giới hạn cơ bản.
- Ghi nhận các giới hạn hiện tại và đề xuất hướng cải tiến phù hợp.

## 3. Phạm vi

Hệ thống hiện có tài khoản learner/editor/admin; danh mục bài đã xuất bản; trang
chi tiết bài; lưu bản nháp mã; chạy thử; nộp bài và xem lịch sử; giao diện biên
tập, xuất bản, lưu trữ bài; và quản lý tài khoản ở vai trò admin. Bài hỗ trợ chế
độ `leetcode` và `stdio`, với ngôn ngữ chạy hiện tại là C++17.

Đồ án chưa bao gồm cuộc thi lập trình, bảng xếp hạng, diễn đàn, thanh toán, hỗ
trợ nhiều ngôn ngữ chấm, hay cụm worker phân tán. Worker hiện chạy cùng tiến
trình backend; endpoint chạy thử gọi Docker trực tiếp từ API để thuận tiện cho
bản demo. Đây là giới hạn triển khai cần được tính đến khi đánh giá sản phẩm.

## 4. Phương pháp thực hiện

Quy trình thực hiện gồm khảo sát yêu cầu, phân tích tác nhân và dữ liệu, thiết
kế API/cơ sở dữ liệu, triển khai backend và giao diện, tích hợp runner Docker,
sau đó kiểm tra theo các kịch bản chức năng. Thời gian và kết quả kiểm thử cụ
thể cần được bổ sung theo nhật ký thực hiện thực tế; báo cáo này không tự giả
định ngày hoàn thành hoặc kết quả chạy kiểm thử.

---

# Chương 1. Tổng quan đề tài

## 1.1. Bài toán

Một nền tảng chấm bài cần quản lý đồng thời nội dung bài, phiên bản bộ test,
mã nguồn đã nộp và công việc thực thi. Đặc biệt, test ẩn không được hiển thị
cho người học; kết quả một bài nộp phải gắn với đúng phiên bản đề và bộ test
được dùng tại thời điểm nộp.

## 1.2. Đối tượng sử dụng

| Tác nhân | Vai trò trong hệ thống |
|---|---|
| Khách | Đăng ký/đăng nhập; có thể xem danh mục và nội dung bài đã xuất bản theo API công khai. |
| Người học (`learner`) | Lưu bản nháp, chạy thử, nộp bài và xem lịch sử/kết quả của chính mình. |
| Biên tập viên (`editor`) | Tạo và quản lý bài thuộc quyền sở hữu; chuẩn bị mã driver, mã khởi tạo và test; xuất bản hoặc lưu trữ bài. |
| Quản trị viên (`admin`) | Quản lý bài trên toàn hệ thống và quản lý vai trò/trạng thái tài khoản. |

Quyền được xác minh ở backend. Việc ẩn nút trên trình duyệt không thay thế cho
kiểm tra quyền của API. Bài đã có lượt nộp không thể xóa vĩnh viễn; người có
quyền quản lý có thể lưu trữ để giữ lịch sử.

## 1.3. Yêu cầu chức năng

1. Đăng ký, đăng nhập, làm mới phiên, đăng xuất và quản lý hồ sơ.
2. Liệt kê bài đã xuất bản; tìm kiếm theo từ khóa; lọc độ khó/chủ đề; phân trang.
3. Xem nội dung, giới hạn, ví dụ công khai và mã khởi tạo bài.
4. Lưu bản nháp mã nguồn theo tài khoản và bài tập.
5. Chạy thử mã C++17 với input do người học cung cấp.
6. Nộp bài vào hàng đợi; theo dõi trạng thái, verdict và lịch sử nộp.
7. Editor/admin tạo, cập nhật, thử nghiệm, xuất bản, lưu trữ bài; xóa bài chưa
   có lượt nộp.
8. Admin tìm kiếm/phân trang tài khoản và cập nhật vai trò hoặc trạng thái theo
   các quy tắc bảo vệ tài khoản.

## 1.4. Yêu cầu phi chức năng

- **Bảo mật:** xác thực token; kiểm tra role và quyền sở hữu phía server; không
  trả test ẩn cho API người học; không thực thi mã người dùng trực tiếp trong
  tiến trình ứng dụng.
- **Tính toàn vẹn:** submission và judge job được tạo trong cùng transaction;
  test gắn với phiên bản bài.
- **Giới hạn tài nguyên:** runner kiểm soát thời gian, bộ nhớ, số tiến trình,
  output và mạng của container.
- **Khả năng sử dụng:** giao diện có trạng thái tải, lỗi, rỗng; hỗ trợ chỉnh sửa
  đề Markdown và mã C++ bằng Monaco.
- **Khả năng bảo trì:** chia handler/service, dùng SQL migration có phiên bản,
  và tách dữ liệu giao diện tĩnh khỏi xử lý nghiệp vụ.

## 1.5. Sơ đồ phân rã chức năng

```mermaid
flowchart TD
    A["AlgoHub - nền tảng luyện tập và chấm bài"]
    A --> B["Tài khoản và xác thực"]
    A --> C["Học và luyện tập"]
    A --> D["Nộp và chấm bài"]
    A --> E["Quản lý nội dung"]
    A --> F["Quản trị tài khoản"]
    B --> B1["Đăng ký / đăng nhập"]
    B --> B2["Hồ sơ / mật khẩu"]
    B --> B3["Làm mới / kết thúc phiên"]
    C --> C1["Danh sách, tìm kiếm, lọc"]
    C --> C2["Chi tiết và ví dụ"]
    C --> C3["Lưu bản nháp"]
    C --> C4["Chạy thử"]
    D --> D1["Tạo submission"]
    D --> D2["Worker lấy job"]
    D --> D3["Docker biên dịch và chạy test"]
    D --> D4["Lưu verdict và lịch sử"]
    E --> E1["Tạo / sửa bài và test"]
    E --> E2["Chạy workspace"]
    E --> E3["Xuất bản / lưu trữ"]
    E --> E4["Xóa bài chưa có submission"]
    F --> F1["Tìm kiếm và phân trang"]
    F --> F2["Cập nhật vai trò / trạng thái"]
```

## 1.6. Sơ đồ ca sử dụng

```mermaid
flowchart LR
    guest["Khách"]
    learner["Người học"]
    editor["Biên tập viên"]
    admin["Quản trị viên"]

    subgraph system["AlgoHub"]
        auth(["Đăng ký / đăng nhập"])
        browse(["Duyệt và xem bài công khai"])
        draft(["Lưu bản nháp"])
        run(["Chạy thử"])
        submit(["Nộp bài"])
        history(["Xem lịch sử và kết quả"])
        author(["Tạo / sửa bài và test"])
        publish(["Xuất bản / lưu trữ bài"])
        delete(["Xóa bài chưa có bài nộp"])
        users(["Quản lý tài khoản"])
    end

    guest --> auth
    guest --> browse
    learner --> auth
    learner --> browse
    learner --> draft
    learner --> run
    learner --> submit
    learner --> history
    editor --> author
    editor --> publish
    editor --> delete
    admin --> author
    admin --> publish
    admin --> delete
    admin --> users
```

## 1.7. Danh sách các Use case hệ thống

| ID | Tên Use case | Actor | Ý nghĩa |
|---|---|---|---|
| UC01 | Đăng ký tài khoản | Khách | Tạo tài khoản mới để sử dụng các chức năng cần xác thực. |
| UC02 | Đăng nhập | Khách | Xác thực thông tin và bắt đầu phiên làm việc. |
| UC03 | Đăng xuất | Người dùng đã đăng nhập | Kết thúc phiên hiện tại và thu hồi refresh token tương ứng. |
| UC04 | Xem và cập nhật hồ sơ | Người dùng đã đăng nhập | Xem thông tin tài khoản và cập nhật thông tin hồ sơ được phép. |
| UC05 | Đổi mật khẩu | Người dùng đã đăng nhập | Thay đổi mật khẩu tài khoản sau khi cung cấp thông tin xác thực cần thiết. |
| UC06 | Duyệt và lọc danh mục bài | Khách qua API công khai; người dùng trên giao diện | Tìm bài theo từ khóa, độ khó hoặc tag và xem kết quả phân trang. |
| UC07 | Xem chi tiết bài tập | Khách qua API công khai; người dùng trên giao diện | Đọc đề, giới hạn, ví dụ công khai và thông tin cần thiết để giải bài. |
| UC08 | Lưu bản nháp lời giải | Người học | Lưu mã nguồn cá nhân gắn với tài khoản và bài tập. |
| UC09 | Chạy thử lời giải | Người học | Biên dịch và chạy mã C++17 với input do người học cung cấp. |
| UC10 | Nộp lời giải | Người học | Tạo bài nộp và đưa công việc chấm vào hàng đợi xử lý. |
| UC11 | Xem lịch sử và kết quả nộp | Người học | Theo dõi trạng thái, verdict và thông tin kết quả của các bài nộp thuộc tài khoản. |
| UC12 | Tạo và cập nhật bài tập | Editor (bài do mình quản lý); admin | Khai báo hoặc chỉnh sửa nội dung, thông tin và cấu hình bài tập theo quyền được cấp. |
| UC13 | Quản lý workspace và bộ test | Editor (bài do mình quản lý); admin | Chỉnh sửa các tệp phục vụ bài, ví dụ và test case. |
| UC14 | Chạy thử workspace bài tập | Editor (bài do mình quản lý); admin | Kiểm tra driver, lời giải mẫu và dữ liệu test trước khi phát hành bài. |
| UC15 | Xuất bản hoặc lưu trữ bài | Editor (bài do mình quản lý); admin | Đưa bài đủ điều kiện lên danh mục công khai hoặc lưu trữ bài không còn sử dụng. |
| UC16 | Xóa bài chưa có bài nộp | Editor (bài do mình quản lý); admin | Xóa bài chưa phát sinh submission; bài có lịch sử phải được lưu trữ để bảo toàn dữ liệu. |
| UC17 | Quản lý tài khoản | Admin | Tìm kiếm tài khoản và cập nhật vai trò hoặc trạng thái theo quy tắc bảo vệ của hệ thống. |
| UC18 | Đăng xuất khỏi mọi thiết bị | Người dùng đã đăng nhập | Thu hồi các refresh token của tài khoản và kết thúc các phiên làm việc khác. |

> **Lưu ý:** Một số API danh mục và chi tiết bài là công khai, nhưng giao diện
> trang chủ hiện yêu cầu phiên đăng nhập ở phía trình duyệt. Các thao tác của
> editor bị giới hạn theo quyền sở hữu bài; admin có phạm vi quản lý toàn hệ
> thống. Bảng này mô tả chức năng đã triển khai, không bao gồm chức năng dự kiến
> như thi đấu, bảng xếp hạng hoặc thảo luận.

---

# Chương 2. Công nghệ sử dụng

## 2.1. Ngôn ngữ và nền tảng

| Thành phần | Công nghệ | Vai trò trong đồ án |
|---|---|---|
| Backend | Rust, Axum, Tokio | Xử lý HTTP, API, middleware xác thực và worker bất đồng bộ. |
| Truy cập dữ liệu | SQLx, MySQL | Truy vấn có tham số, transaction và migration cơ sở dữ liệu. |
| Frontend | HTML, CSS, JavaScript thuần | Giao diện tĩnh được backend phục vụ; chưa có frontend riêng trong thư mục `frontend/`. |
| Soạn thảo | Monaco Editor | Soạn Markdown và mã C++17 trong trang bài/trang biên tập. |
| Thực thi | Docker, GCC C++17 | Biên dịch và chạy chương trình trong container hạn chế tài nguyên. |
| Giao tiếp | HTTP JSON, JWT | Trao đổi dữ liệu giữa trình duyệt và API; access token dùng cho các route bảo vệ. |

## 2.2. Backend Rust/Axum

Axum cung cấp định tuyến và trích xuất dữ liệu request; Tokio vận hành server
bất đồng bộ và worker trong tiến trình. Handler tiếp nhận yêu cầu, kiểm tra
đầu vào, gọi SQLx hoặc service phù hợp rồi tạo HTTP response.

## 2.3. MySQL và SQLx

MySQL lưu thông tin tài khoản, bài tập, ví dụ, nhãn, test, bản nháp mã, bài nộp,
kết quả từng test, công việc chấm, refresh token và log kiểm toán. Các thay đổi
cấu trúc được quản lý bằng migration; không sửa ngược migration đã áp dụng.

## 2.4. Giao diện web

Giao diện HTML/CSS/JavaScript được đặt trong `rs_judge/static/`. JavaScript gọi
API, cập nhật trạng thái và dựng các thành phần tương tác. Monaco được tải để
soạn Markdown/C++; khi không tải được, trang biên tập có vùng nhập dự phòng.

## 2.5. Docker runner

Runner đóng gói mã nguồn và input để chạy container C++17 không mạng, giới hạn
CPU/bộ nhớ/số tiến trình và kích thước output. Luồng chấm chính được worker
xử lý; chức năng chạy thử là endpoint riêng phục vụ trải nghiệm tương tác.
Giới hạn container hiện phù hợp mục đích đồ án/demo, chưa thay thế quy trình
đánh giá an toàn và cô lập production.

## 2.6. Kiến trúc triển khai

```mermaid
flowchart LR
    Browser["Trình duyệt<br/>HTML / CSS / JavaScript"]
    Api["Rust + Axum<br/>Web tĩnh, API, xác thực"]
    Db[("MySQL<br/>tài khoản, bài, test, submissions, jobs")]
    Worker["Tokio worker<br/>chạy cùng backend"]
    Docker["Docker sandbox<br/>GCC / C++17"]
    Files["Workspace theo bài<br/>driver, Solution, test files"]

    Browser -->|"HTTP / JSON"| Api
    Api <-->|"SQLx / SQL"| Db
    Api -->|"Tạo submission + job<br/>trong transaction"| Db
    Worker -->|"Claim job / cập nhật kết quả"| Db
    Worker -->|"Mã nguồn + test"| Docker
    Api -->|"Chạy thử trực tiếp"| Docker
    Api --> Files
    Worker --> Files
```

> Worker không phải tiến trình riêng trong bản hiện tại. Filesystem chứa workspace
> bài tập và các tệp test theo phiên bản; cơ sở dữ liệu lưu metadata, trạng thái
> và dữ liệu bài/test cần thiết cho luồng ứng dụng.

---

# Chương 3. Phân tích và thiết kế hệ thống

## 3.1. Kiến trúc module

Backend được chia theo trách nhiệm: `main.rs` cấu hình router và middleware;
`handlers/` nhận/đáp ứng HTTP; `services/` chứa xử lý token, tệp bài, runner và
worker; `models/` định nghĩa dữ liệu; `static/` chứa giao diện. MySQL là kho dữ
liệu chính cho các thực thể nghiệp vụ và hàng đợi chấm.

## 3.2. Mô hình dữ liệu

```mermaid
erDiagram
    USERS ||--o{ PROBLEMS : creates
    USERS ||--o{ SUBMISSIONS : submits
    USERS ||--o{ PROBLEM_CODE_DRAFTS : saves
    USERS ||--o{ REFRESH_TOKENS : owns
    USERS o|--o{ AUDIT_LOGS : acts
    PROBLEMS ||--o{ PROBLEM_EXAMPLES : exposes
    PROBLEMS ||--o{ PROBLEM_TAGS : classifies
    PROBLEMS ||--o{ TEST_CASES : tests
    PROBLEMS ||--o{ SUBMISSIONS : receives
    PROBLEMS ||--o{ PROBLEM_CODE_DRAFTS : has
    SUBMISSIONS ||--o{ SUBMISSION_TEST_RESULTS : produces
    SUBMISSIONS ||--o| JUDGE_JOBS : queues

    USERS {
        bigint id PK
        varchar email UK
        varchar password_hash
        varchar display_name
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
        enum judge_mode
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
    TEST_CASES {
        bigint id PK
        bigint problem_id FK
        int problem_version
        smallint ordinal
        boolean is_hidden
        varchar input_file
        varchar output_file
        text input_text
        text expected_output
    }
    PROBLEM_CODE_DRAFTS {
        bigint user_id PK, FK
        bigint problem_id PK, FK
        text source_code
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
        datetime expires_at
        datetime revoked_at
    }
    AUDIT_LOGS {
        bigint id PK
        bigint actor_user_id FK
        varchar action
        varchar entity_type
        bigint entity_id
    }
```

### Vai trò các thực thể chính

| Thực thể | Trách nhiệm |
|---|---|
| `users` | Danh tính tài khoản, thông tin xác thực, role và trạng thái. |
| `problems` | Nội dung bài, giới hạn, chế độ chấm, trạng thái và version. |
| `problem_examples`, `problem_tags` | Ví dụ công khai và nhãn phân loại. |
| `test_cases` | Metadata bộ test, thứ tự, version, cờ ẩn và tham chiếu tệp input/output. |
| `problem_code_drafts` | Bản nháp mã cá nhân theo cặp người dùng/bài tập. |
| `submissions` | Mã nguồn bất biến của lần nộp, trạng thái và verdict tổng hợp. |
| `judge_jobs` | Công việc worker cần claim, lease, retry và hoàn tất. |
| `submission_test_results` | Verdict và số liệu từng test, không chứa nội dung test ẩn. |
| `refresh_tokens`, `audit_logs` | Quản lý phiên làm mới và lưu dấu thao tác hệ thống. |

## 3.3. Biểu đồ lớp khái niệm

```mermaid
classDiagram
    class User {
        +id
        +email
        +displayName
        +role
        +status
    }
    class Problem {
        +id
        +slug
        +title
        +difficulty
        +status
        +judgeMode
        +version
    }
    class ProblemExample {
        +ordinal
        +input
        +output
        +explanation
    }
    class TestCase {
        +problemVersion
        +ordinal
        +isHidden
        +inputFile
        +outputFile
    }
    class CodeDraft {
        +sourceCode
        +updatedAt
    }
    class Submission {
        +problemVersion
        +sourceCode
        +status
        +verdict
    }
    class JudgeJob {
        +state
        +attempts
        +leaseUntil
    }
    class TestResult {
        +ordinal
        +verdict
        +runtimeMs
        +memoryKb
    }

    User "1" --> "0..*" Problem : owns
    User "1" --> "0..*" Submission : creates
    User "1" --> "0..*" CodeDraft : saves
    Problem "1" --> "0..*" ProblemExample : displays
    Problem "1" --> "0..*" TestCase : contains
    Problem "1" --> "0..*" Submission : receives
    Problem "1" --> "0..*" CodeDraft : has
    Submission "1" --> "0..1" JudgeJob : schedules
    Submission "1" --> "0..*" TestResult : records
```

## 3.4. Hoạt động đăng nhập

```mermaid
flowchart TD
    A([Bắt đầu]) --> B["Mở trang đăng nhập"]
    B --> C["Nhập email và mật khẩu"]
    C --> D["Gửi yêu cầu đăng nhập"]
    D --> E{"Dữ liệu hợp lệ<br/>và tài khoản hoạt động?"}
    E -- Không --> F["Trả lỗi xác thực"]
    F --> C
    E -- Có --> G["Tạo access token"]
    G --> H["Đặt refresh token trong cookie"]
    H --> I["Lưu thông tin phiên phía trình duyệt"]
    I --> J["Chuyển đến giao diện chính"]
    J --> K([Kết thúc])
```

## 3.5. Hoạt động nộp và chấm bài

```mermaid
flowchart TD
    A([Bắt đầu]) --> B["Người học gửi mã nguồn"]
    B --> C["API xác thực, kiểm tra quyền và dữ liệu"]
    C --> D{"Bài đã xuất bản<br/>và request hợp lệ?"}
    D -- Không --> E["Trả lỗi phù hợp"]
    E --> Z([Kết thúc])
    D -- Có --> F["Transaction: tạo submission và judge job"]
    F --> G{"Commit thành công?"}
    G -- Không --> H["Rollback và trả lỗi hệ thống"]
    H --> Z
    G -- Có --> I["Trả 202 Accepted cùng ID"]
    I --> J["Worker claim job bằng lease"]
    J --> K["Đọc test đúng problem version"]
    K --> L["Biên dịch và chạy trong Docker"]
    L --> M{"Kết quả các test"}
    M -- Tất cả đạt --> N["Ghi Accepted"]
    M -- Có test sai --> O["Ghi verdict tương ứng"]
    M -- Lỗi hạ tầng --> P["Retry có giới hạn hoặc ghi System Error"]
    N --> Q["Trình duyệt poll trạng thái"]
    O --> Q
    P --> Q
    Q --> Z
```

## 3.6. Biểu đồ tuần tự nộp bài

```mermaid
sequenceDiagram
    actor Learner as Người học
    participant Web as Giao diện web
    participant API as Axum API
    participant DB as MySQL
    participant Worker as Tokio worker
    participant Docker as Docker runner

    Learner->>Web: Nhấn Nộp bài
    Web->>API: POST /problems/{slug}/submit
    API->>API: Xác thực token, quyền và dữ liệu
    API->>DB: BEGIN
    API->>DB: INSERT submission
    API->>DB: INSERT judge_job
    API->>DB: COMMIT
    API-->>Web: 202 Accepted + submission ID
    Worker->>DB: Claim job và tạo lease
    Worker->>DB: Đọc bài, version và test
    Worker->>Docker: Biên dịch/chạy mã C++17
    Docker-->>Worker: Exit code, output, runtime
    Worker->>DB: Ghi verdict và kết quả test
    Web->>API: GET /submissions/{id}
    API->>DB: Đọc trạng thái có kiểm tra chủ sở hữu
    DB-->>API: Trạng thái và kết quả được phép xem
    API-->>Web: JSON trạng thái/verdict
    Web-->>Learner: Hiển thị kết quả
```

## 3.7. Bảo vệ dữ liệu và quy tắc chấm

- Các route được bảo vệ xác minh access token; role hiện tại được lấy từ dữ
  liệu tài khoản thay vì chỉ tin thông tin role do trình duyệt gửi.
- Các thao tác quản lý bài kiểm tra quyền editor/admin và quyền sở hữu.
- API bài công khai chỉ trả ví dụ công khai; test ẩn và đáp án mong đợi không
  được cung cấp cho người học.
- Submission lưu `problem_version`; test cũng được gắn với version để luồng chấm
  xác định đúng bộ dữ liệu.
- Runner chuẩn hóa kết quả theo quy tắc của ứng dụng và giới hạn tài nguyên khi
  chạy trong container. Lỗi biên dịch, lỗi chạy, sai kết quả và lỗi hạ tầng là
  các trạng thái khác nhau.
- Xóa vĩnh viễn chỉ áp dụng cho bài chưa có submission; nếu đã có lịch sử, dùng
  lưu trữ thay vì xóa.

---

# Chương 4. Kết quả xây dựng

## 4.1. Các chức năng đã triển khai

| Nhóm | Kết quả hiện có |
|---|---|
| Xác thực | Đăng ký, đăng nhập, làm mới phiên, đăng xuất, hồ sơ, đổi mật khẩu. |
| Danh mục bài | Danh sách bài đã xuất bản, tìm kiếm, lọc và phân trang. |
| Trang luyện tập | Xem đề, ví dụ, soạn C++17, lưu nháp, chạy thử, nộp và xem lịch sử. |
| Biên tập bài | Tạo/sửa bài, chỉnh workspace, quản lý test, thử workspace, xuất bản và lưu trữ. |
| Quản lý bài | Xóa bài chưa có submission; giữ lại bài có lịch sử bằng lưu trữ. |
| Quản trị tài khoản | Tìm kiếm/phân trang, cập nhật vai trò và trạng thái với kiểm tra quyền backend. |
| Bộ chấm | Worker nền trong backend sử dụng Docker để biên dịch/chạy C++17 và lưu kết quả. |

> Bảng này phản ánh mã nguồn tại thời điểm soạn báo cáo. Cần xác nhận lại trên
> phiên bản chạy thực tế trước khi dùng làm biên bản nghiệm thu.

## 4.2. Ảnh chụp giao diện website

Chụp ảnh từ phiên bản ứng dụng đang chạy, che email/tên tài khoản hoặc dữ liệu
cá nhân không cần thiết, rồi lưu ảnh vào `docs/images/bao-cao/`. Thay các đường
dẫn bên dưới nếu cấu trúc thư mục ảnh thay đổi. Các đường dẫn hiện là vị trí
chờ chèn ảnh, chưa phải ảnh đã được tạo.

### Hình 4.1. Trang đăng nhập

![Ảnh chụp trang đăng nhập](./images/bao-cao/01-dang-nhap.png)

*Gợi ý ảnh: hiển thị form đăng nhập và trạng thái giao diện; không để lộ mật khẩu.*

### Hình 4.2. Trang đăng ký

![Ảnh chụp trang đăng ký](./images/bao-cao/02-dang-ky.png)

### Hình 4.3. Danh mục bài tập

![Ảnh chụp danh mục bài tập](./images/bao-cao/03-danh-muc-bai-tap.png)

### Hình 4.4. Chi tiết bài và trình soạn thảo

![Ảnh chụp trang giải bài](./images/bao-cao/04-chi-tiet-va-editor.png)

*Gợi ý ảnh: chụp đề bài, ví dụ, editor C++17 và khu vực testcase trong cùng màn hình.*

### Hình 4.5. Kết quả chạy thử hoặc nộp bài

![Ảnh chụp kết quả chấm](./images/bao-cao/05-ket-qua-cham.png)

### Hình 4.6. Lịch sử nộp bài

![Ảnh chụp lịch sử nộp bài](./images/bao-cao/06-lich-su-nop.png)

### Hình 4.7. Danh sách quản lý bài tập

![Ảnh chụp trang quản lý bài](./images/bao-cao/07-quan-ly-bai.png)

### Hình 4.8. Form biên tập bài tập

![Ảnh chụp form biên tập bài](./images/bao-cao/08-bien-tap-bai.png)

### Hình 4.9. Trang quản lý tài khoản

![Ảnh chụp quản lý tài khoản](./images/bao-cao/09-quan-ly-tai-khoan.png)

### Hình 4.10. Trang hồ sơ tài khoản

![Ảnh chụp hồ sơ tài khoản](./images/bao-cao/10-ho-so.png)

## 4.3. Kịch bản kiểm thử đề xuất

Các mục dưới đây là kịch bản cần chạy và ghi nhận trên môi trường nghiệm thu;
không phải tuyên bố rằng các kiểm thử đã được thực hiện.

| Mã | Kịch bản | Kết quả mong đợi |
|---|---|---|
| TC-01 | Đăng nhập bằng thông tin hợp lệ | Tạo phiên và chuyển đến giao diện chính. |
| TC-02 | Đăng nhập sai mật khẩu | Từ chối truy cập và hiển thị thông báo phù hợp. |
| TC-03 | Mở danh mục, tìm theo từ khóa và lọc độ khó | Chỉ hiển thị bài đã xuất bản phù hợp điều kiện. |
| TC-04 | Chạy thử chương trình C++17 với input hợp lệ | Trả output hoặc thông báo lỗi biên dịch/chạy rõ ràng. |
| TC-05 | Nộp bài và xem trạng thái | Tạo submission/job, worker xử lý và cập nhật verdict. |
| TC-06 | Người học yêu cầu dữ liệu test ẩn | API không trả test ẩn hoặc expected output. |
| TC-07 | Editor truy cập bài không thuộc quyền sở hữu | Backend từ chối truy cập. |
| TC-08 | Editor/admin xóa bài chưa có lượt nộp | Bài bị xóa sau khi xác nhận và biến mất khỏi danh sách quản lý. |
| TC-09 | Xóa bài đã có lượt nộp | Backend từ chối; lịch sử được giữ và bài có thể lưu trữ. |
| TC-10 | Người không phải admin gọi API quản lý tài khoản | Backend trả lỗi quyền truy cập. |

## 4.4. Đánh giá

Hệ thống đã kết nối được các thành phần thiết yếu của một ứng dụng luyện tập:
giao diện người học, API xác thực, cơ sở dữ liệu bài tập, hàng đợi chấm và Docker
runner. Việc phân quyền ở backend, version hóa test và lưu mã nguồn submission
là các yếu tố quan trọng giúp dữ liệu và lịch sử có thể truy vết.

Do đây là ứng dụng đồ án/demo, hiệu năng và mức độ an toàn chưa được chứng minh
qua kiểm thử tải hoặc đánh giá bảo mật độc lập. Worker chạy cùng backend, chạy
thử dùng Docker trực tiếp từ API, và hệ thống chỉ hỗ trợ C++17. Những điểm này
cần được nêu rõ khi trình bày kết quả.

---

# Kết luận và hướng phát triển

## Kết quả đạt được

Đề tài đã xây dựng được ứng dụng web hỗ trợ đăng ký/đăng nhập, tìm và đọc bài,
soạn/lưu mã C++17, chạy thử, nộp bài, theo dõi kết quả; đồng thời cung cấp giao
diện quản lý nội dung cho editor/admin và quản lý tài khoản cho admin. Backend
được tổ chức bằng Rust/Axum, dữ liệu lưu trong MySQL và việc chấm mã được thực
hiện bằng Docker runner kết hợp worker nền.

Quá trình thực hiện giúp củng cố kiến thức về thiết kế API, mô hình dữ liệu,
phân quyền, transaction, xử lý bất đồng bộ, giao diện web và triển khai chương
trình trong môi trường có giới hạn.

## Hạn chế hiện tại

- Chỉ hỗ trợ C++17; chưa có nhiều ngôn ngữ hoặc cấu hình compiler linh hoạt.
- Worker nằm trong tiến trình backend, chưa tách dịch vụ hoặc triển khai nhiều
  worker độc lập.
- Endpoint chạy thử gọi Docker trực tiếp từ API, chưa tối ưu cho tải lớn.
- Chưa có contest, bảng xếp hạng, thảo luận, thông báo email hoặc phân tích
  thống kê nâng cao.
- Cần bổ sung kết quả kiểm thử có ghi nhận, kiểm thử tải và đánh giá an toàn
  trước khi triển khai cho người dùng thực tế.

## Hướng phát triển

1. Tách worker chấm thành tiến trình/dịch vụ độc lập và tăng cường giám sát
   hàng đợi, retry, timeout và phục hồi job.
2. Bổ sung kiểm thử tự động cho API, quyền truy cập, dữ liệu test và luồng
   submission.
3. Tăng cường vận hành sandbox, giới hạn đồng thời, quản lý workspace tạm và
   quan sát tài nguyên.
4. Mở rộng hỗ trợ ngôn ngữ sau khi thiết kế được pipeline biên dịch/chạy an
   toàn cho từng runtime.
5. Cải thiện khả năng truy cập, responsive, thống kê tiến độ và trải nghiệm
   lịch sử nộp bài.
6. Hoàn thiện quy trình backup/restore và đánh giá bảo mật trước triển khai.

---

# Tài liệu tham khảo

1. Tài liệu Rust: <https://www.rust-lang.org/learn>
2. Tài liệu Axum: <https://docs.rs/axum/latest/axum/>
3. Tài liệu Tokio: <https://tokio.rs/>
4. Tài liệu SQLx: <https://docs.rs/sqlx/latest/sqlx/>
5. Tài liệu MySQL: <https://dev.mysql.com/doc/>
6. Tài liệu Docker: <https://docs.docker.com/>
7. Tài liệu Mermaid: <https://mermaid.js.org/>
8. Mã nguồn và tài liệu thiết kế của đề tài: thư mục `rs_judge/` và `docs/`
   trong repository.

---

## Phụ lục A. Hướng dẫn hoàn thiện ảnh và thông tin bìa

1. Điền thông tin trường, sinh viên, mã số, lớp và giảng viên trên trang bìa.
2. Chạy ứng dụng, chụp từng trang ở các mục Hình 4.1–4.10.
3. Lưu ảnh theo đúng tên tệp trong `docs/images/bao-cao/`; tạo thư mục nếu
   chưa có.
4. Thay ảnh minh họa bằng ảnh thật, tránh chụp token, mật khẩu, email thật hoặc
   dữ liệu cá nhân không cần thiết.
5. Kiểm tra sơ đồ Mermaid bằng trình xem hỗ trợ Mermaid hoặc xuất sang SVG/PNG
   trước khi chuyển báo cáo sang định dạng nộp.
6. Bổ sung ngày kiểm thử, môi trường chạy, cấu hình máy và kết quả thực tế vào
   mục 4.3; không để lại nhận định chưa được xác minh.
