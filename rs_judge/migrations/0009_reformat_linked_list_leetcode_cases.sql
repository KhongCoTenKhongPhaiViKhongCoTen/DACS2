-- Hiển thị ví dụ và test phiên bản hiện tại theo định dạng tham số LeetCode.
UPDATE problems
SET
    input_description = 'Nhập theo định dạng LeetCode gồm ba dòng: head = [các giá trị], position = vị trí cần chèn, value = giá trị cần chèn.',
    output_description = 'In danh sách sau khi chèn dưới dạng mảng, ví dụ [10, 20, 99, 30, 40].',
    constraints_md = 'Gọi n là số node trong head.\n- 0 <= n <= 1000\n- 0 <= position <= n\n- -10000 <= value <= 10000\n- Mỗi giá trị trong danh sách nằm trong khoảng -10000 đến 10000'
WHERE slug = 'insert-node-linked-list';

UPDATE problem_examples AS e
JOIN problems AS p ON p.id = e.problem_id
SET
    e.input_text = CASE e.ordinal
        WHEN 1 THEN 'head = [10, 20, 30, 40]\nposition = 2\nvalue = 99'
        WHEN 2 THEN 'head = [1, 2, 3]\nposition = 0\nvalue = 5'
    END,
    e.output_text = CASE e.ordinal
        WHEN 1 THEN '[10, 20, 99, 30, 40]'
        WHEN 2 THEN '[5, 1, 2, 3]'
    END
WHERE p.slug = 'insert-node-linked-list'
  AND e.ordinal IN (1, 2);

UPDATE test_cases AS tc
JOIN problems AS p ON p.id = tc.problem_id
SET
    tc.input_text = CASE tc.ordinal
        WHEN 1 THEN 'head = [10, 20, 30, 40]\nposition = 2\nvalue = 99'
        WHEN 2 THEN 'head = [1, 2, 3]\nposition = 0\nvalue = 5'
        WHEN 3 THEN 'head = [10, 20, 30]\nposition = 3\nvalue = 40'
        WHEN 4 THEN 'head = []\nposition = 0\nvalue = 7'
        WHEN 5 THEN 'head = [9]\nposition = 1\nvalue = 0'
        WHEN 6 THEN 'head = [1, 1, 1]\nposition = 1\nvalue = 1'
    END,
    tc.expected_output = CASE tc.ordinal
        WHEN 1 THEN '[10, 20, 99, 30, 40]'
        WHEN 2 THEN '[5, 1, 2, 3]'
        WHEN 3 THEN '[10, 20, 30, 40]'
        WHEN 4 THEN '[7]'
        WHEN 5 THEN '[9, 0]'
        WHEN 6 THEN '[1, 1, 1, 1]'
    END,
    tc.input_file = NULL,
    tc.output_file = NULL
WHERE p.slug = 'insert-node-linked-list'
  AND tc.problem_version = p.version
  AND tc.ordinal BETWEEN 1 AND 6;
