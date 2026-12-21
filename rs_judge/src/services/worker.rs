use sqlx::{Row, mysql::MySql};

use crate::{
    services::{problem_files, runner},
    state::AppState,
};

const MAX_ATTEMPTS: u32 = 5;
const LEASE_SECONDS: i64 = 120;

pub async fn run(state: AppState) {
    let worker_owner = format!("rs-judge-worker-{}", std::process::id());

    loop {
        match claim_job(&state, &worker_owner).await {
            Ok(Some(job)) => {
                if let Err(error) = process_job(&state, &worker_owner, job).await {
                    tracing::error!(%error, "Judge worker gặp lỗi khi xử lý job");
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%error, "Judge worker không lấy được job");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                continue;
            }
        }

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
}

struct Job {
    job_id: u64,
    submission_id: u64,
    attempts: u32,
    problem_id: u64,
    problem_slug: String,
    problem_version: u32,
    judge_mode: String,
    time_limit_ms: u32,
    memory_limit_mb: u16,
    source_code: String,
}

async fn claim_job(state: &AppState, worker_owner: &str) -> Result<Option<Job>, sqlx::Error> {
    let mut tx = state.db.begin().await?;
    let row = sqlx::query(
        "SELECT j.id AS job_id, j.submission_id, j.attempts,
                s.problem_id, s.problem_version, s.source_code,
                p.slug, p.judge_mode, p.time_limit_ms, p.memory_limit_mb
         FROM judge_jobs j
         JOIN submissions s ON s.id = j.submission_id
         JOIN problems p ON p.id = s.problem_id
         WHERE (j.state = 'queued'
                OR (j.state = 'leased' AND j.lease_until IS NOT NULL
                    AND j.lease_until < CURRENT_TIMESTAMP(3)))
           AND j.available_at <= CURRENT_TIMESTAMP(3)
         ORDER BY j.available_at, j.id
         LIMIT 1
         FOR UPDATE SKIP LOCKED",
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(row) = row else {
        tx.commit().await?;
        return Ok(None);
    };

    let job_id: u64 = row.try_get("job_id").unwrap_or(0);
    let submission_id: u64 = row.try_get("submission_id").unwrap_or(0);
    let attempts: u32 = row.try_get("attempts").unwrap_or(0);
    if job_id == 0 || submission_id == 0 {
        tx.rollback().await?;
        return Ok(None);
    }

    sqlx::query(
        "UPDATE judge_jobs
         SET state = 'leased', attempts = attempts + 1,
             lease_owner = ?, lease_until = DATE_ADD(CURRENT_TIMESTAMP(3), INTERVAL ? SECOND)
         WHERE id = ?",
    )
    .bind(worker_owner)
    .bind(LEASE_SECONDS)
    .bind(job_id as i64)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE submissions
         SET status = 'running', started_at = COALESCE(started_at, CURRENT_TIMESTAMP(3))
         WHERE id = ?",
    )
    .bind(submission_id as i64)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Some(Job {
        job_id,
        submission_id,
        attempts: attempts + 1,
        problem_id: row.try_get("problem_id").unwrap_or(0),
        problem_slug: row.try_get("slug").unwrap_or_default(),
        problem_version: row.try_get("problem_version").unwrap_or(1),
        judge_mode: row
            .try_get("judge_mode")
            .unwrap_or_else(|_| "leetcode".to_owned()),
        time_limit_ms: row.try_get("time_limit_ms").unwrap_or(1_000),
        memory_limit_mb: row.try_get("memory_limit_mb").unwrap_or(128),
        source_code: row.try_get("source_code").unwrap_or_default(),
    }))
}

async fn process_job(state: &AppState, worker_owner: &str, job: Job) -> Result<(), String> {
    let stored_tests = match problem_files::load_test_cases(
        &state.db,
        job.problem_id,
        Some(&job.problem_slug),
        job.problem_version,
    )
    .await
    {
        Ok(tests) => tests,
        Err(error) => {
            let message = format!("Không đọc được test case: {error}");
            finalize_system_error(state, &job, &message, true).await?;
            return Ok(());
        }
    };

    if stored_tests.is_empty() {
        finalize_system_error(state, &job, "Bài tập chưa có bộ test để chấm.", true).await?;
        return Ok(());
    }

    let driver_code = if job.judge_mode == "leetcode" {
        match problem_files::read_workspace_files(job.problem_id, Some(&job.problem_slug)) {
            Ok((driver, _)) => Some(driver),
            Err(error) => {
                finalize_system_error(
                    state,
                    &job,
                    &format!("Không đọc được driver main.cpp: {error}"),
                    true,
                )
                .await?;
                return Ok(());
            }
        }
    } else {
        None
    };

    let inputs: Vec<String> = stored_tests.iter().map(|test| test.input.clone()).collect();
    let limits = runner::RunLimits {
        time_limit_ms: job.time_limit_ms,
        memory_limit_mb: job.memory_limit_mb,
    };

    let outcome =
        match runner::judge_cpp17(&job.source_code, driver_code.as_deref(), &inputs, &limits).await
        {
            Ok(outcome) => outcome,
            Err(error) => {
                let retryable = matches!(
                    error,
                    runner::RunnerError::Unavailable
                        | runner::RunnerError::Timeout
                        | runner::RunnerError::Configuration
                        | runner::RunnerError::System
                );

                if retryable && job.attempts < MAX_ATTEMPTS {
                    requeue_job(state, &job, 2u64.saturating_pow(job.attempts.min(4))).await?;
                    return Ok(());
                }

                finalize_system_error(
                    state,
                    &job,
                    &format!("Sandbox gặp lỗi: {}", runner_error_message(error)),
                    true,
                )
                .await?;
                return Ok(());
            }
        };

    match outcome {
        runner::JudgeOutcome::CompileError { message } => {
            let mut tx = state.db.begin().await.map_err(|error| error.to_string())?;
            sqlx::query(
                "UPDATE submissions
                 SET status = 'finished', verdict = 'compilation_error',
                     compile_message = ?, runtime_ms = 0,
                     finished_at = CURRENT_TIMESTAMP(3)
                 WHERE id = ?",
            )
            .bind(&message)
            .bind(job.submission_id as i64)
            .execute(&mut *tx)
            .await
            .map_err(|error| error.to_string())?;
            finish_job(&mut tx, job.job_id, worker_owner)
                .await
                .map_err(|error| error.to_string())?;
            tx.commit().await.map_err(|error| error.to_string())?;
        }
        runner::JudgeOutcome::Executed { tests } => {
            finalize_executed(state, &job, &stored_tests, &tests, worker_owner).await?;
        }
    }

    Ok(())
}

fn runner_error_message(error: runner::RunnerError) -> &'static str {
    match error {
        runner::RunnerError::Unavailable => "Docker không khả dụng",
        runner::RunnerError::Timeout => "Sandbox hết thời gian chờ",
        runner::RunnerError::InvalidInput => "Input không hợp lệ",
        runner::RunnerError::Configuration => "Cấu hình sandbox không hợp lệ",
        runner::RunnerError::System => "Không đọc được kết quả sandbox",
    }
}

async fn requeue_job(state: &AppState, job: &Job, delay_seconds: u64) -> Result<(), String> {
    sqlx::query(
        "UPDATE judge_jobs
         SET state = 'queued', lease_owner = NULL, lease_until = NULL,
             available_at = DATE_ADD(CURRENT_TIMESTAMP(3), INTERVAL ? SECOND),
             last_error_code = 'sandbox_retry'
         WHERE id = ?",
    )
    .bind(delay_seconds as i64)
    .bind(job.job_id as i64)
    .execute(&state.db)
    .await
    .map_err(|error| error.to_string())?;
    Ok(())
}

async fn finalize_system_error(
    state: &AppState,
    job: &Job,
    message: &str,
    finish_job: bool,
) -> Result<(), String> {
    let mut tx = state.db.begin().await.map_err(|error| error.to_string())?;
    sqlx::query(
        "UPDATE submissions
         SET status = 'finished', verdict = 'system_error',
             compile_message = ?, finished_at = CURRENT_TIMESTAMP(3)
         WHERE id = ?",
    )
    .bind(message)
    .bind(job.submission_id as i64)
    .execute(&mut *tx)
    .await
    .map_err(|error| error.to_string())?;

    if finish_job {
        sqlx::query(
            "UPDATE judge_jobs
             SET state = 'dead', lease_owner = NULL, lease_until = NULL,
                 last_error_code = 'system_error'
             WHERE id = ?",
        )
        .bind(job.job_id as i64)
        .execute(&mut *tx)
        .await
        .map_err(|error| error.to_string())?;
    }
    tx.commit().await.map_err(|error| error.to_string())?;
    Ok(())
}

async fn finalize_executed(
    state: &AppState,
    job: &Job,
    stored_tests: &[problem_files::StoredTestCase],
    tests: &[runner::TestExecution],
    worker_owner: &str,
) -> Result<(), String> {
    let mut overall_verdict = "accepted".to_owned();
    let mut total_runtime_ms = 0u32;

    let mut test_results = Vec::with_capacity(stored_tests.len());
    for (test, execution) in stored_tests.iter().zip(tests.iter()) {
        let verdict = if execution.exit_code == Some(124) {
            "time_limit_exceeded"
        } else if execution.exit_code != Some(0) {
            "runtime_error"
        } else if runner::normalize_judge_output(&execution.stdout)
            == runner::normalize_judge_output(&test.expected_output)
        {
            "accepted"
        } else {
            "wrong_answer"
        };

        if overall_verdict == "accepted" && verdict != "accepted" {
            overall_verdict = verdict.to_owned();
        }
        total_runtime_ms = total_runtime_ms.saturating_add(execution.runtime_ms);
        test_results.push((test.ordinal, verdict, execution.runtime_ms));
    }

    let mut tx = state.db.begin().await.map_err(|error| error.to_string())?;
    sqlx::query(
        "UPDATE submissions
         SET status = 'finished', verdict = ?, runtime_ms = ?,
             finished_at = CURRENT_TIMESTAMP(3)
         WHERE id = ?",
    )
    .bind(&overall_verdict)
    .bind(total_runtime_ms as i64)
    .bind(job.submission_id as i64)
    .execute(&mut *tx)
    .await
    .map_err(|error| error.to_string())?;

    for (ordinal, verdict, runtime_ms) in test_results {
        sqlx::query(
            "INSERT INTO submission_test_results (submission_id, ordinal, verdict, runtime_ms)
             VALUES (?, ?, ?, ?) 
             ON DUPLICATE KEY UPDATE verdict = VALUES(verdict), runtime_ms = VALUES(runtime_ms)",
        )
        .bind(job.submission_id as i64)
        .bind(ordinal as i64)
        .bind(verdict)
        .bind(runtime_ms as i64)
        .execute(&mut *tx)
        .await
        .map_err(|error| error.to_string())?;
    }

    finish_job(&mut tx, job.job_id, worker_owner)
        .await
        .map_err(|error| error.to_string())?;
    tx.commit().await.map_err(|error| error.to_string())?;
    Ok(())
}

async fn finish_job(
    tx: &mut sqlx::Transaction<'_, MySql>,
    job_id: u64,
    worker_owner: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE judge_jobs
         SET state = 'done', lease_owner = NULL, lease_until = NULL
         WHERE id = ? AND lease_owner = ?",
    )
    .bind(job_id as i64)
    .bind(worker_owner)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
