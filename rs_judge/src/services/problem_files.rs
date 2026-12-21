use std::path::{Component, Path, PathBuf};

use sqlx::{MySqlPool, Row};

pub const DEFAULT_STDIO_CODE: &str = r#"#include <bits/stdc++.h>
using namespace std;

int main() {

    return 0;
}
"#;

#[derive(Debug, Clone)]
pub struct StoredTestCase {
    pub ordinal: u16,
    pub input: String,
    pub expected_output: String,
    pub input_file: String,
    pub output_file: String,
    pub is_hidden: bool,
    pub score: u32,
}

pub fn problem_dir(problem_id: u64) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Solution/problems")
        .join(problem_id.to_string())
}

fn seed_dir(slug: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Solution/seed")
        .join(slug)
}

fn template_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Solution/template/cpp")
}

fn normalize_lf(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn safe_join(base: &Path, relative: &str) -> Option<PathBuf> {
    let rel = Path::new(relative);
    if rel.is_absolute() {
        return None;
    }
    let mut result = base.to_path_buf();
    for component in rel.components() {
        match component {
            Component::Normal(part) => result.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(result)
}

pub fn ensure_workspace(problem_id: u64, slug: Option<&str>) -> std::io::Result<PathBuf> {
    let target = problem_dir(problem_id);
    let template = template_dir();
    let seed = slug
        .filter(|value| !value.is_empty())
        .map(seed_dir)
        .filter(|path| path.is_dir());

    std::fs::create_dir_all(&target)?;
    for name in ["main.cpp", "Solution.cpp"] {
        let destination = target.join(name);
        if !destination.exists() {
            let source = seed
                .as_ref()
                .map(|dir| dir.join(name))
                .filter(|path| path.is_file())
                .unwrap_or_else(|| template.join(name));
            std::fs::copy(source, destination)?;
        }
    }
    Ok(target)
}

pub fn read_workspace_files(
    problem_id: u64,
    slug: Option<&str>,
) -> std::io::Result<(String, String)> {
    let dir = ensure_workspace(problem_id, slug)?;
    let main_cpp = std::fs::read_to_string(dir.join("main.cpp"))?;
    let solution_cpp = std::fs::read_to_string(dir.join("Solution.cpp"))?;
    Ok((main_cpp, solution_cpp))
}

pub fn save_workspace_file(
    problem_id: u64,
    name: &str,
    content: &str,
) -> std::io::Result<()> {
    let dir = problem_dir(problem_id);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(name), normalize_lf(content))
}

pub fn starter_code_for_problem(problem_id: u64, slug: &str, judge_mode: &str) -> String {
    if judge_mode == "leetcode"
        && let Ok((_, solution_cpp)) = read_workspace_files(problem_id, Some(slug))
    {
        return solution_cpp;
    }
    DEFAULT_STDIO_CODE.to_owned()
}

pub fn write_test_case_files(
    problem_id: u64,
    version: u32,
    ordinal: usize,
    input: &str,
    expected_output: &str,
) -> std::io::Result<(String, String)> {
    let base = problem_dir(problem_id);
    let version_dir = base.join("tests").join(format!("v{version}"));
    std::fs::create_dir_all(&version_dir)?;

    let stem = format!("{ordinal:02}");
    let rel_in = format!("tests/v{version}/{stem}.in");
    let rel_out = format!("tests/v{version}/{stem}.out");

    std::fs::write(version_dir.join(format!("{stem}.in")), normalize_lf(input))?;
    std::fs::write(
        version_dir.join(format!("{stem}.out")),
        normalize_lf(expected_output),
    )?;

    Ok((rel_in, rel_out))
}

pub fn remove_version_tests(problem_id: u64, version: u32) {
    let dir = problem_dir(problem_id)
        .join("tests")
        .join(format!("v{version}"));
    if dir.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

pub fn remove_workspace(problem_id: u64) -> std::io::Result<()> {
    match std::fs::remove_dir_all(problem_dir(problem_id)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub async fn load_test_cases(
    db: &MySqlPool,
    problem_id: u64,
    slug: Option<&str>,
    version: u32,
) -> Result<Vec<StoredTestCase>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT ordinal, input_file, output_file, input_text, expected_output, is_hidden, score \
         FROM test_cases WHERE problem_id = ? AND problem_version = ? ORDER BY ordinal",
    )
    .bind(problem_id as i64)
    .bind(version as i64)
    .fetch_all(db)
    .await?;

    let base = problem_dir(problem_id);
    let mut results = Vec::with_capacity(rows.len());

    for row in rows {
        let ordinal: u16 = row.try_get("ordinal")?;
        let input_file: Option<String> = row.try_get("input_file")?;
        let output_file: Option<String> = row.try_get("output_file")?;
        let db_input: String = row.try_get("input_text")?;
        let db_output: String = row.try_get("expected_output")?;
        let is_hidden: bool = row.try_get("is_hidden")?;
        let score: u32 = row.try_get("score")?;

        let existing_pair = match (input_file.as_deref(), output_file.as_deref()) {
            (Some(in_rel), Some(out_rel)) if !in_rel.is_empty() && !out_rel.is_empty() => {
                match (safe_join(&base, in_rel), safe_join(&base, out_rel)) {
                    (Some(in_path), Some(out_path)) if in_path.is_file() && out_path.is_file() => {
                        match (
                            std::fs::read_to_string(&in_path),
                            std::fs::read_to_string(&out_path),
                        ) {
                            (Ok(in_content), Ok(out_content)) => Some((
                                in_rel.to_owned(),
                                out_rel.to_owned(),
                                in_content,
                                out_content,
                            )),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        };

        let (final_in_rel, final_out_rel, final_in, final_out) = if let Some(found) = existing_pair
        {
            found
        } else {
            // Nếu dữ liệu test được seed sẵn trong DB/seed folder, ghi ra tệp v{version} để đồng bộ sang lưu tệp.
            let seed_test_dir = slug
                .filter(|value| !value.is_empty())
                .map(|value| seed_dir(value).join("tests"));
            let stem = format!("{ordinal:02}");
            let seed_in = seed_test_dir
                .as_ref()
                .and_then(|dir| std::fs::read_to_string(dir.join(format!("{stem}.in"))).ok());
            let seed_out = seed_test_dir
                .as_ref()
                .and_then(|dir| std::fs::read_to_string(dir.join(format!("{stem}.out"))).ok());

            let in_content = seed_in.unwrap_or(db_input);
            let out_content = seed_out.unwrap_or(db_output);
            let (rel_in, rel_out) = write_test_case_files(
                problem_id,
                version,
                usize::from(ordinal),
                &in_content,
                &out_content,
            )
            .map_err(sqlx::Error::Io)?;

            let _ = sqlx::query(
                    "UPDATE test_cases SET input_file = ?, output_file = ?, input_text = '', expected_output = '' \
                     WHERE problem_id = ? AND problem_version = ? AND ordinal = ?",
                )
                .bind(&rel_in)
                .bind(&rel_out)
                .bind(problem_id as i64)
                .bind(version as i64)
                .bind(ordinal as i64)
                .execute(db)
                .await;

            (rel_in, rel_out, in_content, out_content)
        };

        results.push(StoredTestCase {
            ordinal,
            input: final_in,
            expected_output: final_out,
            input_file: final_in_rel,
            output_file: final_out_rel,
            is_hidden,
            score,
        });
    }

    Ok(results)
}
