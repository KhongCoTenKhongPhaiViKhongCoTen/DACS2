-- Chuyển phần mô tả Two Sum sang giao diện hàm kiểu LeetCode.
UPDATE problems
SET statement_md = 'Cho mảng số nguyên nums và số nguyên target, hãy trả về chỉ số của hai phần tử sao cho tổng của chúng bằng target.\n\nBạn có thể giả định mỗi đầu vào có đúng một đáp án và không được sử dụng cùng một phần tử hai lần.\n\nBạn có thể trả về hai chỉ số theo bất kỳ thứ tự nào.',
    input_description = 'nums là mảng số nguyên; target là giá trị cần tìm.',
    output_description = 'Trả về một mảng gồm hai chỉ số của các phần tử có tổng bằng target.'
WHERE slug = 'two-sum';

UPDATE problem_examples AS pe
JOIN problems AS p ON p.id = pe.problem_id
JOIN (
    SELECT
        1 AS ordinal,
        '4 9\n2 7 11 15' AS input_text,
        '0 1' AS output_text,
        'nums[0] + nums[1] = 2 + 7 = 9, nên trả về [0, 1].' AS explanation
    UNION ALL
    SELECT
        2,
        '3 6\n3 2 4',
        '1 2',
        'nums[1] + nums[2] = 2 + 4 = 6, nên trả về [1, 2].'
) AS example_data ON example_data.ordinal = pe.ordinal
SET pe.input_text = example_data.input_text,
    pe.output_text = example_data.output_text,
    pe.explanation = example_data.explanation
WHERE p.slug = 'two-sum';

UPDATE test_cases AS tc
JOIN problems AS p
  ON p.id = tc.problem_id
 AND p.version = tc.problem_version
JOIN (
    SELECT 1 AS ordinal, '4 9\n2 7 11 15' AS input_text, '0 1' AS expected_output
    UNION ALL
    SELECT 2, '3 6\n3 2 4', '1 2'
) AS sample_data ON sample_data.ordinal = tc.ordinal
SET tc.input_text = sample_data.input_text,
    tc.expected_output = sample_data.expected_output,
    tc.is_hidden = FALSE,
    tc.score = 20,
    tc.input_file = NULL,
    tc.output_file = NULL
WHERE p.slug = 'two-sum';
