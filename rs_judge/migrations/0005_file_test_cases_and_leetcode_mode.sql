-- Chuyển bộ test sang lưu đường dẫn tệp và thêm chế độ chấm dạng LeetCode.
ALTER TABLE problems
    ADD COLUMN judge_mode ENUM('stdio', 'leetcode') NOT NULL DEFAULT 'leetcode' AFTER memory_limit_mb;

ALTER TABLE test_cases
    ADD COLUMN input_file VARCHAR(255) NULL AFTER ordinal,
    ADD COLUMN output_file VARCHAR(255) NULL AFTER input_file;

UPDATE problems
SET judge_mode = 'leetcode'
WHERE slug = 'two-sum';
