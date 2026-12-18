CREATE TABLE problem_code_drafts (
    user_id BIGINT UNSIGNED NOT NULL,
    problem_id BIGINT UNSIGNED NOT NULL,
    source_code MEDIUMTEXT NOT NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)
        ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (user_id, problem_id),
    KEY ix_code_draft_problem (problem_id),
    CONSTRAINT fk_code_draft_user FOREIGN KEY (user_id)
        REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_code_draft_problem FOREIGN KEY (problem_id)
        REFERENCES problems (id) ON DELETE CASCADE
) ENGINE = InnoDB;

-- Lưu bản nháp C++17 theo từng người dùng và bài tập; không dùng cho bài nộp chính thức.
