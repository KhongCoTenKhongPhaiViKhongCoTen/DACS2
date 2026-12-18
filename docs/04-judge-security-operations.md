# Bộ chấm bài và vận hành an toàn

## Vòng đời worker

1. Claim job queued/lease hết hạn trong transaction ngắn; tăng attempts, đặt owner và lease_until.
2. Đọc submission đúng problem version và lấy đúng phiên bản bộ test tương ứng từ MySQL; không ghi input, expected output hay test ẩn vào log.
3. Tạo workspace ngẫu nhiên, quyền tối thiểu; tên source cố định, không nhận đường dẫn từ client.
4. Build bằng image compiler pin digest; compiler flags cố định; giới hạn thời gian biên dịch và log.
5. Chạy executable trong container mới cho từng test; cấp stdin, giới hạn stdout/stderr và kill cả process tree khi timeout.
6. Chuẩn hóa CRLF và khoảng trắng cuối dòng theo quy tắc; lưu verdict/thống kê, không lưu raw output của test ẩn.
7. Finalize idempotent; dọn workspace/container cả khi thành công lẫn có exception.

Lỗi hạ tầng được retry có giới hạn và exponential backoff; lỗi mã nguồn không retry. Hết số lần thử thì job dead, submission system_error và phát cảnh báo. Lease phải dài hơn timeout toàn job hoặc được heartbeat. Worker mất lease không được ghi kết quả.

## Nguồn dữ liệu bộ test

MySQL là nguồn dữ liệu chính cho bộ chấm. Quản trị viên/biên tập viên quản lý test qua API quản trị; mỗi test lưu input, expected output, thứ tự, điểm và cờ ẩn trong `test_cases`. Worker truy vấn các test của bài theo phiên bản submission, rồi chuyển input vào executor và so sánh output với expected output. Không đóng gói bộ test sản xuất trong mã nguồn hoặc tệp cấu hình triển khai.

Test mẫu hiển thị trên trang bài là dữ liệu công khai riêng; không dùng việc ẩn nút giao diện làm cơ chế bảo vệ. API học viên chỉ trả test mẫu, còn test ẩn và đáp án chỉ worker/backend được cấp quyền mới đọc. Không gửi expected output/test ẩn về trình duyệt và không ghi chúng vào log hay bảng kết quả.

Khi bài đã xuất bản, thay đổi test phải tạo phiên bản mới hoặc bản snapshot bất biến. Submission lưu phiên bản bài lúc tiếp nhận; worker dùng phiên bản đó để chọn đúng bộ test, tránh việc sửa đề làm thay đổi kết quả chấm của bài nộp cũ. Schema triển khai cần thể hiện quan hệ phiên bản này trước khi bật chấm production.

## Cấu hình container khởi đầu

- Image compiler nội bộ, pin theo sha256 digest.
- Network none; chạy non-root; filesystem gốc read-only; tmpfs có giới hạn.
- Bỏ toàn bộ Linux capabilities; no-new-privileges; seccomp mặc định và AppArmor/SELinux.
- Giới hạn memory theo bài cộng overhead nhỏ; swap bằng memory.
- CPU quota tương đương một core; pids tối đa 64; giới hạn nproc/nofile.
- Wall timeout theo time limit cộng thời gian khởi động; timeout biên dịch riêng.
- stdout/stderr giới hạn ban đầu 4 MiB; chấm dứt tiến trình khi vượt.
- Workspace riêng, có quota; không mount credential, thư mục host hay socket vào sandbox.
- Container tự xóa; tuyệt đối không mount docker.sock bên trong container.

Cần kiểm chứng trên Linux host. Docker mặc định không phải ranh giới an toàn tuyệt đối. Worker là thành phần duy nhất gọi Docker API; API không có quyền Docker. Ưu tiên runtime rootless và tách host worker khỏi DB. Chặn egress ở lớp host/network. Executor gọi argv cố định, không ghép shell command từ input người dùng. Giới hạn file, disk, descriptor và process ngoài bộ nhớ.

Ngoại lệ hiện tại: endpoint chạy thử demo cho phép API gọi Docker trực tiếp để kiểm tra nhanh mã nguồn. Không dùng ngoại lệ này cho production; khi bật nộp bài/chấm bài, phải tách worker và thu hồi quyền Docker khỏi tiến trình API.

Time/memory metrics phụ thuộc kernel/runtime; cần ghi rõ cách đo trong báo cáo, không khẳng định độ chính xác tuyệt đối trên mọi máy.

## Bảo mật web/API

- Dùng Argon2id với tham số benchmark trên máy; dùng thư viện mật mã uy tín.
- Access JWT ngắn hạn; refresh token ngẫu nhiên chỉ lưu hash; rotate mỗi lần dùng, phát hiện replay và thu hồi cả family.
- Cookie HttpOnly/Secure/SameSite; thêm CSRF protection nếu cần.
- Rate limit login/đăng ký/nộp bài/chạy thử theo account/IP; giới hạn payload và số job chờ mỗi người.
- TLS, CORS allowlist, secure headers, SQL bind parameters, sanitize Markdown và escape output.
- Kiểm tra quyền sở hữu ở mọi endpoint submission; role check phía server; test ẩn và source người khác không trả cho learner.
- Không log authorization header, password, token, source hay hidden input. Audit publish, thay test và đổi role.
- Secret store; xoay signing key; pin image; dùng registry riêng. MFA quản trị là hướng production.

## Quyền riêng tư và vận hành

Mã nguồn có thể chứa thông tin cá nhân. Đề xuất lưu submission/source 180 ngày, log 30 ngày cho demo; cần duyệt chính sách trước khi dùng dữ liệu thật. Backup DB được mã hóa và giới hạn quyền; thử restore. Theo dõi health API/DB/worker, queue age/depth, retry/dead jobs, disk scratch và Docker failure. API không nhận submission nếu không thể enqueue transaction.

Runbook: queue tăng thì kiểm tra worker/daemon/capacity; judge mắc kẹt thì kiểm tra lease và orphan container; DB down thì dừng enqueue và khôi phục kết nối; scratch đầy thì dừng worker và dọn tài nguyên. Docker/kernel vulnerability, giới hạn sai, thiếu test và race worker là rủi ro còn lại. Chỉ chạy trên máy riêng không chứa credential/dữ liệu nhạy cảm; cần review adversarial trước khi mở công khai.
