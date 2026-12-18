-- Thêm 1 bài tập mẫu đã xuất bản để kiểm thử trang giải bài dạng LeetCode.
-- Chỉ chèn khi đã có ít nhất một người dùng trong bảng users và slug 'two-sum' chưa tồn tại.
INSERT INTO problems (
    owner_id,
    slug,
    title,
    statement_md,
    input_description,
    output_description,
    constraints_md,
    difficulty,
    time_limit_ms,
    memory_limit_mb,
    status,
    version,
    published_at
)
SELECT
    u.id,
    'two-sum',
    'Tổng hai số (Two Sum)',
    'Cho một mảng số nguyên nums gồm n phần tử và một số nguyên target.\n\nHãy tìm hai chỉ số khác nhau i và j (0 <= i < j < n) sao cho nums[i] + nums[j] == target.\n\nDữ liệu đảm bảo luôn tồn tại đúng một cặp chỉ số thỏa mãn yêu cầu. Hãy in ra hai chỉ số i và j theo thứ tự tăng dần, cách nhau bởi một khoảng trắng.',
    '- Dòng đầu tiên chứa hai số nguyên n và target.\n- Dòng thứ hai chứa n số nguyên nums[0], nums[1], ..., nums[n - 1], cách nhau bởi khoảng trắng.',
    'In ra hai số nguyên i và j (0 <= i < j < n) cách nhau bởi một khoảng trắng.',
    '- 2 <= n <= 10^5\n- -10^9 <= nums[i] <= 10^9\n- -10^9 <= target <= 10^9\n- Luôn có duy nhất một đáp án hợp lệ.',
    'easy',
    1000,
    128,
    'published',
    1,
    CURRENT_TIMESTAMP(3)
FROM (
    SELECT id
    FROM users
    ORDER BY FIELD(role, 'admin', 'editor', 'learner'), id
    LIMIT 1
) AS u
WHERE NOT EXISTS (
    SELECT 1 FROM problems WHERE slug = 'two-sum'
);

INSERT IGNORE INTO problem_tags (problem_id, tag)
SELECT p.id, t.tag
FROM problems p
CROSS JOIN (
    SELECT 'mảng' AS tag
    UNION ALL
    SELECT 'bảng băm' AS tag
) AS t
WHERE p.slug = 'two-sum';

INSERT IGNORE INTO problem_examples (problem_id, ordinal, input_text, output_text, explanation)
SELECT p.id, e.ordinal, e.input_text, e.output_text, e.explanation
FROM problems p
CROSS JOIN (
    SELECT
        1 AS ordinal,
        '4 9\n2 7 11 15' AS input_text,
        '0 1' AS output_text,
        'Vì nums[0] + nums[1] == 2 + 7 == 9, nên kết quả là 0 1.' AS explanation
    UNION ALL
    SELECT
        2 AS ordinal,
        '3 6\n3 2 4' AS input_text,
        '1 2' AS output_text,
        'Vì nums[1] + nums[2] == 2 + 4 == 6, nên kết quả là 1 2.' AS explanation
) AS e
WHERE p.slug = 'two-sum';

INSERT IGNORE INTO test_cases (problem_id, problem_version, ordinal, input_text, expected_output, is_hidden, score)
SELECT p.id, p.version, tc.ordinal, tc.input_text, tc.expected_output, tc.is_hidden, tc.score
FROM problems p
CROSS JOIN (
    SELECT 1 AS ordinal, '4 9\n2 7 11 15' AS input_text, '0 1' AS expected_output, FALSE AS is_hidden, 20 AS score
    UNION ALL
    SELECT 2 AS ordinal, '3 6\n3 2 4' AS input_text, '1 2' AS expected_output, FALSE AS is_hidden, 20 AS score
    UNION ALL
    SELECT 3 AS ordinal, '2 6\n3 3' AS input_text, '0 1' AS expected_output, TRUE AS is_hidden, 60 AS score
) AS tc
WHERE p.slug = 'two-sum';
