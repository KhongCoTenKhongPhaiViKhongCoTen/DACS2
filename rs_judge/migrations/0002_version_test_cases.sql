-- Giữ bộ test bất biến theo phiên bản bài để các submission cũ dùng lại được.
ALTER TABLE test_cases
    ADD COLUMN problem_version INT UNSIGNED NOT NULL DEFAULT 1 AFTER problem_id;

-- Gắn các test đã tồn tại với phiên bản hiện tại của bài.
UPDATE test_cases AS tc
JOIN problems AS p ON p.id = tc.problem_id
SET tc.problem_version = p.version;

ALTER TABLE test_cases
    DROP INDEX uq_test_order,
    DROP INDEX ix_test_problem,
    ADD UNIQUE KEY uq_test_version_order(problem_id, problem_version, ordinal),
    ADD KEY ix_test_problem_version(problem_id, problem_version);
