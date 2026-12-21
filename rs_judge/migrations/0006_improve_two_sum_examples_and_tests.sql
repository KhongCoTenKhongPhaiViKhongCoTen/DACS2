-- Cải thiện ví dụ công khai và bổ sung các trường hợp kiểm thử cho Two Sum.
UPDATE problem_examples AS pe
JOIN problems AS p ON p.id = pe.problem_id
JOIN (
    SELECT
        1 AS ordinal,
        '5 9\n2 7 11 15 1' AS input_text,
        '0 1' AS output_text,
        'Hai phần tử đầu tiên có tổng 2 + 7 = 9, nên in ra hai chỉ số 0 1.' AS explanation
    UNION ALL
    SELECT
        2,
        '5 -2\n0 -3 8 1 6',
        '1 3',
        'nums[1] + nums[3] = -3 + 1 = -2, nên in ra hai chỉ số 1 3.'
) AS example_data ON example_data.ordinal = pe.ordinal
SET pe.input_text = example_data.input_text,
    pe.output_text = example_data.output_text,
    pe.explanation = example_data.explanation
WHERE p.slug = 'two-sum';

INSERT INTO problem_examples (problem_id, ordinal, input_text, output_text, explanation)
SELECT p.id, example_data.ordinal, example_data.input_text,
       example_data.output_text, example_data.explanation
FROM problems AS p
CROSS JOIN (
    SELECT
        1 AS ordinal,
        '5 9\n2 7 11 15 1' AS input_text,
        '0 1' AS output_text,
        'Hai phần tử đầu tiên có tổng 2 + 7 = 9, nên in ra hai chỉ số 0 1.' AS explanation
    UNION ALL
    SELECT
        2,
        '5 -2\n0 -3 8 1 6',
        '1 3',
        'nums[1] + nums[3] = -3 + 1 = -2, nên in ra hai chỉ số 1 3.'
) AS example_data
WHERE p.slug = 'two-sum'
  AND NOT EXISTS (
      SELECT 1
      FROM problem_examples AS existing
      WHERE existing.problem_id = p.id
        AND existing.ordinal = example_data.ordinal
  );

UPDATE test_cases AS tc
JOIN problems AS p
  ON p.id = tc.problem_id
 AND p.version = tc.problem_version
JOIN (
    SELECT 1 AS ordinal, '5 9\n2 7 11 15 1' AS input_text, '0 1' AS expected_output, FALSE AS is_hidden, 20 AS score
    UNION ALL
    SELECT 2, '5 -2\n0 -3 8 1 6', '1 3', FALSE, 20
    UNION ALL
    SELECT 3, '2 6\n3 3', '0 1', TRUE, 15
    UNION ALL
    SELECT 4, '6 10\n1 2 3 4 5 6', '3 5', TRUE, 15
    UNION ALL
    SELECT 5, '3 2000000000\n1000000000 2 1000000000', '0 2', TRUE, 15
    UNION ALL
    SELECT 6, '5 -7\n-10 3 8 0 5', '0 1', TRUE, 15
) AS test_data ON test_data.ordinal = tc.ordinal
SET tc.input_text = test_data.input_text,
    tc.expected_output = test_data.expected_output,
    tc.is_hidden = test_data.is_hidden,
    tc.score = test_data.score,
    tc.input_file = NULL,
    tc.output_file = NULL
WHERE p.slug = 'two-sum';

INSERT IGNORE INTO test_cases (
    problem_id,
    problem_version,
    ordinal,
    input_file,
    output_file,
    input_text,
    expected_output,
    is_hidden,
    score
)
SELECT p.id, p.version, test_data.ordinal, NULL, NULL, test_data.input_text,
       test_data.expected_output, test_data.is_hidden, test_data.score
FROM problems AS p
CROSS JOIN (
    SELECT 1 AS ordinal, '5 9\n2 7 11 15 1' AS input_text, '0 1' AS expected_output, FALSE AS is_hidden, 20 AS score
    UNION ALL
    SELECT 2, '5 -2\n0 -3 8 1 6', '1 3', FALSE, 20
    UNION ALL
    SELECT 3, '2 6\n3 3', '0 1', TRUE, 15
    UNION ALL
    SELECT 4, '6 10\n1 2 3 4 5 6', '3 5', TRUE, 15
    UNION ALL
    SELECT 5, '3 2000000000\n1000000000 2 1000000000', '0 2', TRUE, 15
    UNION ALL
    SELECT 6, '5 -7\n-10 3 8 0 5', '0 1', TRUE, 15
) AS test_data
WHERE p.slug = 'two-sum'
  AND NOT EXISTS (
      SELECT 1
      FROM test_cases AS existing
      WHERE existing.problem_id = p.id
        AND existing.problem_version = p.version
        AND existing.ordinal = test_data.ordinal
  );
