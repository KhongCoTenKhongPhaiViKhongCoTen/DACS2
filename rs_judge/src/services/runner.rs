use std::{process::Stdio, time::Duration};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Serialize;
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

const MAX_OUTPUT_BYTES: usize = 65_536;
const MAX_SOURCE_BYTES: usize = 65_536;
const MAX_INPUT_BYTES: usize = 1_048_576;

#[derive(Debug)]
pub enum RunnerError {
    Unavailable,
    Timeout,
    InvalidInput,
    Configuration,
    System,
}

#[derive(Debug)]
pub struct RunLimits {
    pub time_limit_ms: u32,
    pub memory_limit_mb: u16,
}

#[derive(Debug, Serialize)]
pub struct RunOutput {
    pub kind: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

#[derive(Debug)]
pub struct TestExecution {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub runtime_ms: u32,
}

#[derive(Debug)]
pub enum JudgeOutcome {
    CompileError { message: String },
    Executed { tests: Vec<TestExecution> },
}

fn output_text(bytes: &[u8]) -> String {
    let full_text = String::from_utf8_lossy(bytes);
    let mut text = String::new();
    for character in full_text.chars() {
        if text.len() + character.len_utf8() > MAX_OUTPUT_BYTES {
            break;
        }
        text.push(character);
    }
    if text.len() < full_text.len() {
        text.push_str("\n...[Kết quả đã được cắt ngắn]");
    }
    text
}

pub fn normalize_judge_output(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n");
    let mut lines: Vec<&str> = normalized.lines().map(|line| line.trim_end()).collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

fn validate_image() -> Result<String, RunnerError> {
    let image = std::env::var("JUDGE_CPP_IMAGE").unwrap_or_else(|_| "gcc:14".to_owned());
    if image.is_empty()
        || !image
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._/:@-".contains(&byte))
    {
        return Err(RunnerError::Configuration);
    }
    Ok(image)
}

fn container_memory(limits: &RunLimits) -> u16 {
    // Bộ nhớ biên dịch cần thêm overhead; giữ tối thiểu 256 MB cho g++.
    limits.memory_limit_mb.saturating_add(128).clamp(256, 512)
}

fn run_timeout_str(limits: &RunLimits) -> String {
    let secs = ((f64::from(limits.time_limit_ms) / 1000.0) + 0.2).clamp(0.3, 6.0);
    format!("{secs:.3}")
}

async fn run_docker(
    image: &str,
    container_memory_mb: u16,
    script: &str,
    stdin_payload: String,
    wait_timeout: Duration,
) -> Result<std::process::Output, RunnerError> {
    let mut child = Command::new("docker")
        .args(["run", "--rm", "-i", "--network=none"])
        .arg(format!("--memory={container_memory_mb}m"))
        .args(["--cpus=1", "--pids-limit=64", "--read-only", "--cap-drop=ALL"])
        .arg("--security-opt=no-new-privileges")
        .arg("--user=65534:65534")
        .arg("--tmpfs=/tmp:rw,exec,nosuid,nodev,size=32m")
        .args(["--workdir=/tmp", image, "sh", "-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| RunnerError::Unavailable)?;

    let writer = child.stdin.take();
    let writer_task = tokio::spawn(async move {
        if let Some(mut stdin) = writer {
            let _ = stdin.write_all(stdin_payload.as_bytes()).await;
            let _ = stdin.shutdown().await;
        }
    });

    let output = timeout(wait_timeout, child.wait_with_output())
        .await
        .map_err(|_| RunnerError::Timeout)?
        .map_err(|_| RunnerError::System)?;
    writer_task.abort();
    let _ = writer_task.await;
    Ok(output)
}

fn build_run_script(run_timeout: &str) -> String {
    format!(
        r#"set -u
IFS= read -r DRIVER_B64
IFS= read -r CODE_B64
if [ -n "$DRIVER_B64" ]; then
    printf '%s' "$DRIVER_B64" | base64 -d > main.cpp
    printf '%s' "$CODE_B64" | base64 -d > Solution.cpp
else
    printf '%s' "$CODE_B64" | base64 -d > main.cpp
fi
if ! g++ -std=c++17 -O2 -pipe main.cpp -o program >/tmp/compile.log 2>&1; then
    head -c 65536 /tmp/compile.log >&2
    exit 200
fi
base64 -d > input.txt
timeout {run_timeout} ./program < input.txt >/tmp/output.log 2>/tmp/runtime.log
code=$?
head -c 65536 /tmp/output.log
head -c 65536 /tmp/runtime.log >&2
exit $code"#
    )
}

fn build_judge_script(run_timeout: &str) -> String {
    format!(
        r#"set -u
IFS= read -r DRIVER_B64
IFS= read -r CODE_B64
if [ -n "$DRIVER_B64" ]; then
    printf '%s' "$DRIVER_B64" | base64 -d > main.cpp
    printf '%s' "$CODE_B64" | base64 -d > Solution.cpp
else
    printf '%s' "$CODE_B64" | base64 -d > main.cpp
fi
if ! g++ -std=c++17 -O2 -pipe main.cpp -o program >/tmp/compile.log 2>&1; then
    head -c 65536 /tmp/compile.log >&2
    exit 200
fi
IFS= read -r COUNT
i=1
while [ "$i" -le "$COUNT" ]; do
    IFS= read -r IN_B64
    printf '%s' "$IN_B64" | base64 -d > input.txt
    start_ms=$(date +%s%3N)
    timeout {run_timeout} ./program < input.txt >/tmp/out.txt 2>/tmp/err.txt
    code=$?
    end_ms=$(date +%s%3N)
    elapsed=$((end_ms - start_ms))
    out_b64=$(head -c 65536 /tmp/out.txt | base64 -w0)
    err_b64=$(head -c 65536 /tmp/err.txt | base64 -w0)
    printf '===TEST_RESULT=== %s %s %s\n%s\n%s\n' "$i" "$code" "$elapsed" "$out_b64" "$err_b64"
    i=$((i + 1))
done"#
    )
}

#[allow(dead_code)]
pub async fn run_cpp17(
    source: &str,
    input: &str,
    limits: &RunLimits,
) -> Result<RunOutput, RunnerError> {
    run_cpp17_with_mode(source, None, input, limits).await
}

pub async fn run_cpp17_with_mode(
    source: &str,
    driver_code: Option<&str>,
    input: &str,
    limits: &RunLimits,
) -> Result<RunOutput, RunnerError> {
    if source.len() > MAX_SOURCE_BYTES
        || driver_code.is_some_and(|driver| driver.len() > MAX_SOURCE_BYTES)
        || input.len() > MAX_INPUT_BYTES
    {
        return Err(RunnerError::InvalidInput);
    }

    let image = validate_image()?;
    let script = build_run_script(&run_timeout_str(limits));
    let driver_b64 = driver_code
        .map(|driver| STANDARD.encode(driver.as_bytes()))
        .unwrap_or_default();
    let code_b64 = STANDARD.encode(source.as_bytes());
    let input_b64 = STANDARD.encode(input.as_bytes());

    let output = run_docker(
        &image,
        container_memory(limits),
        &script,
        format!("{driver_b64}\n{code_b64}\n{input_b64}"),
        Duration::from_secs(30),
    )
    .await?;

    let exit_code = output.status.code();
    let kind = match exit_code {
        Some(0) => "success",
        Some(200) => "compile_error",
        Some(124) => "time_limit",
        Some(_) | None => "runtime_error",
    };

    Ok(RunOutput {
        kind: kind.to_owned(),
        stdout: output_text(&output.stdout),
        stderr: output_text(&output.stderr),
        exit_code,
    })
}

pub async fn judge_cpp17(
    source: &str,
    driver_code: Option<&str>,
    test_inputs: &[String],
    limits: &RunLimits,
) -> Result<JudgeOutcome, RunnerError> {
    if source.len() > MAX_SOURCE_BYTES
        || driver_code.is_some_and(|driver| driver.len() > MAX_SOURCE_BYTES)
        || test_inputs.is_empty()
        || test_inputs.iter().any(|item| item.len() > MAX_INPUT_BYTES)
    {
        return Err(RunnerError::InvalidInput);
    }

    let image = validate_image()?;
    let script = build_judge_script(&run_timeout_str(limits));
    let driver_b64 = driver_code
        .map(|driver| STANDARD.encode(driver.as_bytes()))
        .unwrap_or_default();
    let code_b64 = STANDARD.encode(source.as_bytes());

    let mut payload = format!("{driver_b64}\n{code_b64}\n{}\n", test_inputs.len());
    for input in test_inputs {
        payload.push_str(&STANDARD.encode(input.as_bytes()));
        payload.push('\n');
    }

    let wait_secs = ((test_inputs.len() as u64) * 6 + 25).min(90);
    let output = run_docker(
        &image,
        container_memory(limits),
        &script,
        payload,
        Duration::from_secs(wait_secs),
    )
    .await?;

    if output.status.code() == Some(200) {
        return Ok(JudgeOutcome::CompileError {
            message: output_text(&output.stderr),
        });
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let mut lines = stdout_str.lines();
    let mut tests = Vec::with_capacity(test_inputs.len());

    while let Some(header) = lines.next() {
        let Some(rest) = header.strip_prefix("===TEST_RESULT=== ") else {
            continue;
        };
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(RunnerError::System);
        }
        let exit_code = parts[1].parse::<i32>().ok();
        let runtime_ms = parts[2].parse::<u32>().unwrap_or(0);
        let out_b64 = lines.next().unwrap_or("");
        let err_b64 = lines.next().unwrap_or("");
        let out_bytes = STANDARD
            .decode(out_b64)
            .map_err(|_| RunnerError::System)?;
        let err_bytes = STANDARD
            .decode(err_b64)
            .map_err(|_| RunnerError::System)?;

        tests.push(TestExecution {
            exit_code,
            stdout: output_text(&out_bytes),
            stderr: output_text(&err_bytes),
            runtime_ms,
        });
    }

    if tests.len() != test_inputs.len() {
        let stderr = output_text(&output.stderr);
        if stderr.contains("dockerDesktopLinuxEngine")
            || stderr.contains("Cannot connect to the Docker daemon")
        {
            return Err(RunnerError::Unavailable);
        }
        return Err(RunnerError::System);
    }

    Ok(JudgeOutcome::Executed { tests })
}
