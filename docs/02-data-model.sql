-- Bản schema tham khảo sau khi áp dụng các migration trong rs_judge/migrations/.
-- Ứng dụng thực thi migration có phiên bản; không chạy tệp tham khảo này.
-- Khi schema thay đổi, tạo migration mới rồi cập nhật bản tham khảo này.
-- Lược đồ MVP Online Judge cho MySQL 8.4. Timestamp lưu UTC.
-- Triển khai thông qua migration có phiên bản và được review.
CREATE TABLE users (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 email VARCHAR(254) NOT NULL,
 password_hash VARCHAR(255) NOT NULL,
 display_name VARCHAR(80) NOT NULL,
 role ENUM('learner','editor','admin') NOT NULL DEFAULT 'learner',
 status ENUM('active','disabled') NOT NULL DEFAULT 'active',
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
 UNIQUE KEY uq_users_email(email), KEY ix_users_role_status(role,status)
) ENGINE=InnoDB;

CREATE TABLE problems (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 owner_id BIGINT UNSIGNED NOT NULL,
 slug VARCHAR(80) NOT NULL,
 title VARCHAR(180) NOT NULL,
 statement_md MEDIUMTEXT NOT NULL,
 input_description TEXT NOT NULL,
 output_description TEXT NOT NULL,
 constraints_md TEXT NOT NULL,
 difficulty ENUM('beginner','easy','medium','hard') NOT NULL DEFAULT 'beginner',
 time_limit_ms INT UNSIGNED NOT NULL DEFAULT 1000,
 memory_limit_mb SMALLINT UNSIGNED NOT NULL DEFAULT 128,
 status ENUM('draft','published','archived') NOT NULL DEFAULT 'draft',
 version INT UNSIGNED NOT NULL DEFAULT 1,
 published_at DATETIME(3) NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
 UNIQUE KEY uq_problem_slug(slug), KEY ix_problem_catalog(status,difficulty,id), KEY ix_problem_owner(owner_id),
 CONSTRAINT fk_problem_owner FOREIGN KEY(owner_id) REFERENCES users(id) ON DELETE RESTRICT,
 CONSTRAINT ck_problem_limits CHECK(time_limit_ms BETWEEN 100 AND 5000 AND memory_limit_mb BETWEEN 32 AND 512)
) ENGINE=InnoDB;

CREATE TABLE problem_examples (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 problem_id BIGINT UNSIGNED NOT NULL,
 ordinal SMALLINT UNSIGNED NOT NULL,
 input_text MEDIUMTEXT NOT NULL,
 output_text MEDIUMTEXT NOT NULL,
 explanation TEXT NULL,
 UNIQUE KEY uq_example_order(problem_id,ordinal),
 CONSTRAINT fk_example_problem FOREIGN KEY(problem_id) REFERENCES problems(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE problem_tags (
 problem_id BIGINT UNSIGNED NOT NULL,
 tag VARCHAR(40) NOT NULL,
 PRIMARY KEY(problem_id,tag), KEY ix_tag_lookup(tag,problem_id),
 CONSTRAINT fk_tag_problem FOREIGN KEY(problem_id) REFERENCES problems(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE problem_code_drafts (
 user_id BIGINT UNSIGNED NOT NULL,
 problem_id BIGINT UNSIGNED NOT NULL,
 source_code MEDIUMTEXT NOT NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
 PRIMARY KEY(user_id,problem_id), KEY ix_code_draft_problem(problem_id),
 CONSTRAINT fk_code_draft_user FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE,
 CONSTRAINT fk_code_draft_problem FOREIGN KEY(problem_id) REFERENCES problems(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE test_cases (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 problem_id BIGINT UNSIGNED NOT NULL,
 problem_version INT UNSIGNED NOT NULL,
 ordinal SMALLINT UNSIGNED NOT NULL,
 input_text MEDIUMTEXT NOT NULL,
 expected_output MEDIUMTEXT NOT NULL,
 is_hidden BOOLEAN NOT NULL DEFAULT TRUE,
 score INT UNSIGNED NOT NULL DEFAULT 0,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 UNIQUE KEY uq_test_version_order(problem_id,problem_version,ordinal), KEY ix_test_problem_version(problem_id,problem_version),
 CONSTRAINT fk_test_problem FOREIGN KEY(problem_id) REFERENCES problems(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE submissions (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 user_id BIGINT UNSIGNED NOT NULL,
 problem_id BIGINT UNSIGNED NOT NULL,
 problem_version INT UNSIGNED NOT NULL,
 language VARCHAR(32) NOT NULL DEFAULT 'cpp17',
 source_code MEDIUMTEXT NOT NULL,
 status ENUM('queued','running','finished','cancelled') NOT NULL DEFAULT 'queued',
 verdict ENUM('accepted','wrong_answer','compilation_error','runtime_error','time_limit_exceeded','memory_limit_exceeded','output_limit_exceeded','system_error','cancelled') NULL,
 runtime_ms INT UNSIGNED NULL,
 memory_kb INT UNSIGNED NULL,
 compile_message TEXT NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 started_at DATETIME(3) NULL,
 finished_at DATETIME(3) NULL,
 KEY ix_sub_user_created(user_id,created_at DESC,id DESC),
 KEY ix_sub_problem_created(problem_id,created_at DESC), KEY ix_sub_status_created(status,created_at),
 CONSTRAINT fk_sub_user FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE RESTRICT,
 CONSTRAINT fk_sub_problem FOREIGN KEY(problem_id) REFERENCES problems(id) ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE submission_test_results (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 submission_id BIGINT UNSIGNED NOT NULL,
 ordinal SMALLINT UNSIGNED NOT NULL,
 verdict ENUM('accepted','wrong_answer','runtime_error','time_limit_exceeded','memory_limit_exceeded','output_limit_exceeded','system_error') NOT NULL,
 runtime_ms INT UNSIGNED NULL,
 memory_kb INT UNSIGNED NULL,
 -- Không lưu input/output test ẩn trong bảng kết quả.
 UNIQUE KEY uq_result_order(submission_id,ordinal),
 CONSTRAINT fk_result_submission FOREIGN KEY(submission_id) REFERENCES submissions(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE judge_jobs (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 submission_id BIGINT UNSIGNED NOT NULL,
 state ENUM('queued','leased','done','dead') NOT NULL DEFAULT 'queued',
 attempts TINYINT UNSIGNED NOT NULL DEFAULT 0,
 available_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 lease_owner VARCHAR(100) NULL,
 lease_until DATETIME(3) NULL,
 last_error_code VARCHAR(64) NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 UNIQUE KEY uq_job_submission(submission_id), KEY ix_job_claim(state,available_at,id), KEY ix_job_lease(state,lease_until),
 CONSTRAINT fk_job_submission FOREIGN KEY(submission_id) REFERENCES submissions(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE refresh_tokens (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 user_id BIGINT UNSIGNED NOT NULL,
 token_hash BINARY(32) NOT NULL,
 family_id BINARY(16) NOT NULL,
 expires_at DATETIME(3) NOT NULL,
 revoked_at DATETIME(3) NULL,
 replaced_by BIGINT UNSIGNED NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 UNIQUE KEY uq_refresh_hash(token_hash), KEY ix_refresh_user(user_id,expires_at),
 CONSTRAINT fk_refresh_user FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE,
 CONSTRAINT fk_refresh_replacement FOREIGN KEY(replaced_by) REFERENCES refresh_tokens(id) ON DELETE SET NULL
) ENGINE=InnoDB;

CREATE TABLE audit_logs (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 actor_user_id BIGINT UNSIGNED NULL,
 action VARCHAR(80) NOT NULL,
 entity_type VARCHAR(40) NOT NULL,
 entity_id BIGINT UNSIGNED NOT NULL,
 request_id VARCHAR(64) NULL,
 metadata JSON NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 KEY ix_audit_entity(entity_type,entity_id,created_at), KEY ix_audit_actor(actor_user_id,created_at),
 CONSTRAINT fk_audit_actor FOREIGN KEY(actor_user_id) REFERENCES users(id) ON DELETE SET NULL
) ENGINE=InnoDB;

-- Không tạo sẵn tài khoản quản trị hoặc mật khẩu mặc định.
