const catalogView = document.getElementById("catalogView");
const detailView = document.getElementById("detailView");
const solveLayout = document.getElementById("solveLayout");
const detailError = document.getElementById("detailError");
const problemList = document.getElementById("problemList");
const catalogStatus = document.getElementById("catalogStatus");
const pagination = document.getElementById("pagination");
const filterForm = document.getElementById("filterForm");
const problemContent = document.getElementById("problemContent");
const submissionsTabPanel = document.getElementById("submissionsTabPanel");
const submissionsStatus = document.getElementById("submissionsStatus");
const submissionsList = document.getElementById("submissionsList");
const tabDescBtn = document.getElementById("tabDescBtn");
const tabSubmissionsBtn = document.getElementById("tabSubmissionsBtn");
const descPanel = document.getElementById("descPanel");
const codePanel = document.getElementById("codePanel");
const testPanel = document.getElementById("testPanel");
const rightColumn = document.getElementById("rightColumn");
const toggleDescBtn = document.getElementById("toggleDescBtn");
const toggleCodeBtn = document.getElementById("toggleCodeBtn");
const toggleTestBtn = document.getElementById("toggleTestBtn");
const splitMain = document.getElementById("splitMain");
const splitRight = document.getElementById("splitRight");
const solveModeBadge = document.getElementById("solveModeBadge");
const codeEditorHost = document.getElementById("codeEditor");
const codeFallback = document.getElementById("codeFallback");
const editorStatus = document.getElementById("editorStatus");
const runCodeButton = document.getElementById("runCodeButton");
const submitCodeButton = document.getElementById("submitCodeButton");
const judgeNotice = document.getElementById("judgeNotice");
const runInput = document.getElementById("runInput");
const tabTestcaseBtn = document.getElementById("tabTestcaseBtn");
const tabTestResultBtn = document.getElementById("tabTestResultBtn");
const testcaseTabPanel = document.getElementById("testcaseTabPanel");
const testResultTabPanel = document.getElementById("testResultTabPanel");
const testResultEmpty = document.getElementById("testResultEmpty");
const runResultBox = document.getElementById("runResultBox");
const runResultTitle = document.getElementById("runResultTitle");
const runResultOutput = document.getElementById("runResultOutput");
const runResultError = document.getElementById("runResultError");
const submitResultBox = document.getElementById("submitResultBox");
const submitVerdictBadge = document.getElementById("submitVerdictBadge");
const submitSummaryText = document.getElementById("submitSummaryText");
const submitCompileError = document.getElementById("submitCompileError");
const submitTestResults = document.getElementById("submitTestResults");

const pageSize = 20;
let codeEditor = null;
let currentCodeKey = "";
let currentSlug = "";
let currentProblem = null;
let currentExamples = [];
let saveTimer = null;

function clearSession() {
  sessionStorage.removeItem("algohub_access_token");
  sessionStorage.removeItem("algohub_refresh_token"); // Xóa token cũ của phiên bản trước.
  sessionStorage.removeItem("algohub_user");
  sessionStorage.removeItem("algohub_expires_at");
}

function isAuthenticated() {
  return Boolean(
    sessionStorage.getItem("algohub_access_token") &&
      sessionStorage.getItem("algohub_user"),
  );
}

async function refreshAccessToken() {
  try {
    const response = await fetch("/api/v1/auth/refresh", {
      method: "POST",
    });
    if (!response.ok) return false;
    const result = await response.json();
    sessionStorage.setItem("algohub_access_token", result.access_token);
    sessionStorage.setItem(
      "algohub_expires_at",
      String(Date.now() + result.expires_in * 1000),
    );
    return true;
  } catch {
    return false;
  }
}

async function apiFetch(url, options = {}) {
  const token = sessionStorage.getItem("algohub_access_token");
  if (!token) throw new Error("No access token");

  const headers = {
    "Content-Type": "application/json",
    Authorization: `Bearer ${token}`,
    ...options.headers,
  };

  let response = await fetch(url, { ...options, headers });

  // Nếu 401, thử refresh token và retry 1 lần
  if (response.status === 401) {
    const refreshed = await refreshAccessToken();
    if (refreshed) {
      const newToken = sessionStorage.getItem("algohub_access_token");
      headers.Authorization = `Bearer ${newToken}`;
      response = await fetch(url, { ...options, headers });
    }
  }

  return response;
}

function escapeHtml(value) {
  return String(value ?? "").replace(
    /[&<>"']/g,
    (character) =>
      ({
        "&": "&amp;",
        "<": "&lt;",
        ">": "&gt;",
        '"': "&quot;",
        "'": "&#39;",
      })[character],
  );
}

function difficultyLabel(value) {
  return (
    { beginner: "Nhập môn", easy: "Dễ", medium: "Trung bình", hard: "Khó" }[
      value
    ] || value
  );
}

function verdictLabel(value) {
  return (
    {
      accepted: "Accepted",
      wrong_answer: "Wrong Answer",
      compilation_error: "Compilation Error",
      runtime_error: "Runtime Error",
      time_limit_exceeded: "Time Limit Exceeded",
      memory_limit_exceeded: "Memory Limit Exceeded",
      system_error: "System Error",
    }[value] || value || "—"
  );
}

function showCatalog() {
  document.body.classList.remove("is-solving");
  catalogView.hidden = false;
  detailView.hidden = true;
}

function setPanelCollapsed(
  panel,
  button,
  collapsed,
  expandedIcon,
  collapsedIcon,
  label,
) {
  panel.classList.toggle("is-collapsed", collapsed);
  button.setAttribute("aria-expanded", String(!collapsed));
  button.setAttribute(
    "aria-label",
    `${collapsed ? "Mở rộng" : "Thu gọn"} ${label}`,
  );
  button.textContent = collapsed ? collapsedIcon : expandedIcon;
}

toggleDescBtn.addEventListener("click", () => {
  const collapsed = !descPanel.classList.contains("is-collapsed");
  setPanelCollapsed(descPanel, toggleDescBtn, collapsed, "◀", "▶", "đề bài");
  solveLayout.classList.toggle("is-desc-collapsed", collapsed);
});

toggleCodeBtn.addEventListener("click", () => {
  const collapsed = !codePanel.classList.contains("is-collapsed");
  setPanelCollapsed(codePanel, toggleCodeBtn, collapsed, "▾", "▸", "khung code");
  rightColumn.classList.toggle("is-code-collapsed", collapsed);
});

toggleTestBtn.addEventListener("click", () => {
  const collapsed = !testPanel.classList.contains("is-collapsed");
  setPanelCollapsed(testPanel, toggleTestBtn, collapsed, "▾", "▸", "khung test");
  rightColumn.classList.toggle("is-test-collapsed", collapsed);
});

function bindSplitter(separator, axis, resize) {
  const finishResize = (event) => {
    if (separator.hasPointerCapture(event.pointerId)) {
      separator.releasePointerCapture(event.pointerId);
    }
    separator.classList.remove("is-dragging");
  };

  separator.addEventListener("pointerdown", (event) => {
    if (
      event.button !== 0 ||
      !window.matchMedia("(min-width: 901px)").matches
    ) {
      return;
    }
    event.preventDefault();
    separator.setPointerCapture(event.pointerId);
    separator.classList.add("is-dragging");
  });
  separator.addEventListener("pointermove", (event) => {
    if (separator.hasPointerCapture(event.pointerId)) resize(event);
  });
  separator.addEventListener("pointerup", finishResize);
  separator.addEventListener("pointercancel", finishResize);
  separator.addEventListener("keydown", (event) => {
    const direction =
      axis === "x"
        ? event.key === "ArrowLeft"
          ? -1
          : event.key === "ArrowRight"
            ? 1
            : 0
        : event.key === "ArrowUp"
          ? -1
          : event.key === "ArrowDown"
            ? 1
            : 0;
    if (!direction) return;
    event.preventDefault();
    resize(direction);
  });
}

bindSplitter(splitMain, "x", (value) => {
  if (solveLayout.classList.contains("is-desc-collapsed")) return;
  const bounds = solveLayout.getBoundingClientRect();
  const leftWidth =
    typeof value === "number"
      ? descPanel.getBoundingClientRect().width + value * 16
      : value.clientX - bounds.left;
  const maxLeft = bounds.width - 8 - 280;
  if (maxLeft < 240) return;
  solveLayout.style.setProperty(
    "--solve-left",
    `${Math.min(maxLeft, Math.max(240, leftWidth))}px`,
  );
});

bindSplitter(splitRight, "y", (value) => {
  if (
    rightColumn.classList.contains("is-code-collapsed") ||
    rightColumn.classList.contains("is-test-collapsed")
  ) {
    return;
  }
  const bounds = rightColumn.getBoundingClientRect();
  const codeHeight =
    typeof value === "number"
      ? codePanel.getBoundingClientRect().height + value * 16
      : value.clientY - bounds.top;
  const maxCode = bounds.height - 8 - 110;
  if (maxCode < 120) return;
  rightColumn.style.setProperty(
    "--solve-code",
    `${Math.min(maxCode, Math.max(120, codeHeight))}px`,
  );
});

function renderProblem(problem) {
  const tags = problem.tags?.length
    ? problem.tags.map(escapeHtml).join(", ")
    : "—";
  return `<tr>
    <td><a class="problem-code" href="/problems/${encodeURIComponent(problem.slug)}">${escapeHtml(problem.slug)}</a></td>
    <td><a class="problem-name" href="/problems/${encodeURIComponent(problem.slug)}">${escapeHtml(problem.title)}</a></td>
    <td><span class="difficulty difficulty-${escapeHtml(problem.difficulty)}">${escapeHtml(difficultyLabel(problem.difficulty))}</span></td>
    <td class="problem-table-tags">${tags}</td>
  </tr>`;
}

function renderPagination(page, pageSizeValue, total) {
  const pages = Math.ceil(total / pageSizeValue);
  if (pages <= 1) {
    pagination.replaceChildren();
    return;
  }
  pagination.innerHTML = `<button class="btn btn-secondary" type="button" data-page="${page - 1}" ${page <= 1 ? "disabled" : ""}>Trước</button>
    <span>Trang ${page} / ${pages}</span>
    <button class="btn btn-secondary" type="button" data-page="${page + 1}" ${page >= pages ? "disabled" : ""}>Tiếp</button>`;
  pagination.querySelectorAll("button[data-page]").forEach((button) => {
    button.addEventListener("click", () =>
      loadList(Number(button.dataset.page)),
    );
  });
}

async function loadList(page = 1) {
  showCatalog();
  catalogStatus.textContent = "Đang tải danh sách bài tập…";
  problemList.replaceChildren();
  pagination.replaceChildren();

  const params = new URLSearchParams({
    page: String(page),
    page_size: String(pageSize),
  });
  const formData = new FormData(filterForm);
  for (const key of ["q", "difficulty", "tag"]) {
    const value = String(formData.get(key) || "").trim();
    if (value) params.set(key, value);
  }

  try {
    const response = await fetch(`/api/v1/problems?${params}`);
    if (!response.ok)
      throw new Error(
        response.status === 400
          ? "Bộ lọc chưa hợp lệ. Hãy kiểm tra lại."
          : "Không tải được danh sách bài tập.",
      );
    const result = await response.json();
    catalogStatus.textContent =
      result.total === 0
        ? "Chưa có bài tập phù hợp. Thử thay đổi từ khóa hoặc bộ lọc."
        : `${result.total} bài tập`;
    problemList.innerHTML = result.items.length
      ? result.items.map(renderProblem).join("")
      : '<tr><td class="problem-empty" colspan="4">Không có bài tập phù hợp.</td></tr>';
    renderPagination(result.page, result.page_size, result.total);
  } catch (error) {
    catalogStatus.textContent =
      error instanceof TypeError
        ? "Không kết nối được server. Hãy thử tải lại trang."
        : error.message;
  }
}

function starterCode() {
  if (currentProblem?.starter_code) {
    return currentProblem.starter_code;
  }
  return `#include <bits/stdc++.h>\nusing namespace std;\n\nint main() {\n    \n    return 0;\n}`;
}

function getEditorCode() {
  return codeEditor ? codeEditor.getValue() : codeFallback.value;
}

function loadMonacoLoader() {
  if (window.require) return Promise.resolve();
  return new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src =
      "https://cdn.jsdelivr.net/npm/monaco-editor@0.52.2/min/vs/loader.js";
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

async function fetchSavedCode(slug) {
  if (!isAuthenticated()) return null;
  try {
    const response = await apiFetch(
      `/api/v1/problems/${encodeURIComponent(slug)}/code`,
    );
    if (!response.ok) return null;
    const data = await response.json();
    return typeof data.code === "string" ? data.code : null;
  } catch {
    return null;
  }
}

async function saveCodeToServer(slug, code) {
  if (!isAuthenticated() || !code.trim()) return;
  editorStatus.textContent = "Đang lưu mã…";
  try {
    const response = await apiFetch(
      `/api/v1/problems/${encodeURIComponent(slug)}/code`,
      {
        method: "PUT",
        body: JSON.stringify({ code }),
      },
    );
    if (response.status === 401) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }
    editorStatus.textContent = response.ok
      ? "Đã lưu bản nháp trên tài khoản."
      : "Không lưu được lên server; đã lưu trên thiết bị.";
  } catch {
    editorStatus.textContent =
      "Không kết nối được server; đã lưu trên thiết bị.";
  }
}

function handleCodeChange(value) {
  try {
    localStorage.setItem(currentCodeKey, value);
  } catch {}
  if (!isAuthenticated() || !currentSlug) return;
  clearTimeout(saveTimer);
  const slug = currentSlug;
  saveTimer = setTimeout(() => {
    saveCodeToServer(slug, value);
  }, 800);
}

async function setupCodeEditor(problem) {
  currentProblem = problem;
  currentSlug = problem.slug;
  currentExamples = problem.examples || [];
  currentCodeKey = `algohub_code_${problem.slug}_${problem.judge_mode || "stdio"}`;

  let initialCode = starterCode();
  try {
    initialCode = localStorage.getItem(currentCodeKey) || initialCode;
  } catch {}

  const serverCode = await fetchSavedCode(problem.slug);
  let oldDraftWarning = false;
  if (serverCode) {
    if (problem.judge_mode === "leetcode" && /\bint\s+main\s*\(/.test(serverCode)) {
      oldDraftWarning = true;
    }
    initialCode = serverCode;
    try {
      localStorage.setItem(currentCodeKey, initialCode);
    } catch {}
  }
  codeFallback.value = initialCode;

  if (!isAuthenticated()) {
    runCodeButton.disabled = true;
    runCodeButton.title = "Đăng nhập để chạy thử mã";
    submitCodeButton.disabled = true;
    submitCodeButton.title = "Đăng nhập để nộp bài";
    judgeNotice.textContent =
      "Hãy đăng nhập để lưu bản nháp, chạy thử và nộp bài.";
  } else {
    runCodeButton.disabled = false;
    runCodeButton.title = "Biên dịch và chạy thử với input bên dưới";
    submitCodeButton.disabled = false;
    submitCodeButton.title = "Chấm toàn bộ bộ test (kể cả test ẩn)";
    judgeNotice.textContent =
      problem.judge_mode === "leetcode"
        ? ""
        : "Nhấn Chạy để thử với input mẫu, hoặc Nộp bài để chấm toàn bộ bộ test.";
  }

  const sampleSelect = document.getElementById("sampleSelect");
  const sampleOutput = document.getElementById("sampleOutput");
  const updateSample = () => {
    const example = currentExamples[Number(sampleSelect.value)] || {
      input: "",
      output: "",
    };
    runInput.value = example.input;
    sampleOutput.textContent = example.output;
    runResultBox.hidden = true;
    if (submitResultBox.hidden) testResultEmpty.hidden = false;
  };
  sampleSelect.replaceChildren();
  currentExamples.forEach((_, index) => {
    const option = document.createElement("option");
    option.value = String(index);
    option.textContent = `Ví dụ ${index + 1}`;
    sampleSelect.append(option);
  });
  sampleSelect.disabled = currentExamples.length === 0;
  sampleSelect.onchange = updateSample;
  if (currentExamples.length) updateSample();
  else {
    runInput.value = "";
    sampleOutput.textContent = "—";
  }

  runResultBox.hidden = true;
  submitResultBox.hidden = true;
  testResultEmpty.hidden = false;
  switchTestTab("testcase");

  codeEditor?.dispose();
  codeEditor = null;
  try {
    await loadMonacoLoader();
    const base = "https://cdn.jsdelivr.net/npm/monaco-editor@0.52.2/min/";
    window.MonacoEnvironment = {
      getWorkerUrl: () =>
        `data:text/javascript;charset=utf-8,${encodeURIComponent(`importScripts('${base}vs/base/worker/workerMain.js');`)}`,
    };
    window.require.config({ paths: { vs: `${base}vs` } });
    await new Promise((resolve, reject) => {
      window.require(["vs/editor/editor.main"], resolve, reject);
    });
    codeEditorHost.hidden = false;
    codeEditor = window.monaco.editor.create(codeEditorHost, {
      value: initialCode,
      language: "cpp",
      theme: "vs-dark",
      automaticLayout: true,
      minimap: { enabled: false },
      fontSize: 14,
      scrollBeyondLastLine: false,
      tabSize: 4,
    });
    codeFallback.hidden = true;
    codeEditor.onDidChangeModelContent(() => {
      handleCodeChange(codeEditor.getValue());
    });
    editorStatus.textContent = oldDraftWarning
      ? "Bản nháp cũ có hàm main(); bấm Đặt lại mã để lấy mẫu Solution LeetCode."
      : isAuthenticated()
        ? "Đã sẵn sàng · Mã tự động lưu trên tài khoản."
        : "Mã được lưu trên thiết bị này.";
  } catch {
    codeEditorHost.hidden = true;
    codeFallback.hidden = false;
    codeFallback.oninput = () => {
      handleCodeChange(codeFallback.value);
    };
    editorStatus.textContent =
      "Monaco không tải được; đang dùng ô mã dự phòng.";
  }
}

function renderDetail(problem) {
  const tags = problem.tags.length
    ? `<ul class="problem-tags" aria-label="Chủ đề">${problem.tags.map((tag) => `<li>${escapeHtml(tag)}</li>`).join("")}</ul>`
    : "";
  const examples = problem.examples
    .map(
      (example, index) => `<section class="example-block">
      <h3>Ví dụ ${index + 1}</h3>
      <div class="example-columns">
        <div><h4>Đầu vào</h4><pre>${escapeHtml(example.input)}</pre></div>
        <div><h4>Đầu ra</h4><pre>${escapeHtml(example.output)}</pre></div>
      </div>
      ${example.explanation ? `<p>${escapeHtml(example.explanation)}</p>` : ""}
    </section>`,
    )
    .join("");

  document.getElementById("solveProblemTitle").textContent = problem.title;
  solveModeBadge.textContent =
    problem.judge_mode === "leetcode" ? "C++17 · LeetCode" : "C++17 · Stdio";
  problemContent.innerHTML = `<header class="problem-detail-heading">
    <span class="difficulty difficulty-${escapeHtml(problem.difficulty)}">${escapeHtml(difficultyLabel(problem.difficulty))}</span>
    <h1>${escapeHtml(problem.title)}</h1>
    ${tags}
    <p class="problem-limits">Thời gian ${escapeHtml(problem.time_limit_ms)} ms <span aria-hidden="true">·</span> Bộ nhớ ${escapeHtml(problem.memory_limit_mb)} MB</p>
  </header>
  <section class="statement-section"><h2>Đề bài</h2><pre class="statement-text">${escapeHtml(problem.statement_md)}</pre></section>
  <section class="statement-section"><h2>Đầu vào</h2><pre class="statement-text">${escapeHtml(problem.input_description)}</pre></section>
  <section class="statement-section"><h2>Đầu ra</h2><pre class="statement-text">${escapeHtml(problem.output_description)}</pre></section>
  <section class="statement-section"><h2>Giới hạn</h2><pre class="statement-text">${escapeHtml(problem.constraints_md)}</pre></section>
  ${examples ? `<section class="statement-section"><h2>Ví dụ</h2>${examples}</section>` : ""}`;
  setupCodeEditor(problem);
}

async function loadSubmissionsHistory() {
  if (!currentSlug) return;
  if (!isAuthenticated()) {
    submissionsStatus.textContent = "Hãy đăng nhập để xem lịch sử nộp bài.";
    submissionsList.replaceChildren();
    return;
  }
  submissionsStatus.textContent = "Đang tải lịch sử nộp bài…";
  submissionsList.replaceChildren();
  try {
    const response = await apiFetch(
      `/api/v1/problems/${encodeURIComponent(currentSlug)}/submissions`,
    );
    if (!response.ok) throw new Error("Không tải được lịch sử nộp bài.");
    const items = await response.json();
    if (!items.length) {
      submissionsStatus.textContent = "Bạn chưa có lần nộp bài nào cho bài này.";
      return;
    }
    submissionsStatus.textContent = `${items.length} lần nộp gần nhất`;
    submissionsList.innerHTML = items
      .map(
        (item) => `<div class="submission-history-row">
        <span class="verdict-badge verdict-${escapeHtml(item.verdict || "unknown")}">${escapeHtml(verdictLabel(item.verdict))}</span>
        <span class="submission-meta">${item.runtime_ms != null ? `${item.runtime_ms} ms` : "—"}</span>
        <span class="submission-time">${escapeHtml(item.created_at)} UTC</span>
      </div>`,
      )
      .join("");
  } catch (error) {
    submissionsStatus.textContent = error.message;
  }
}

function switchSolveTab(tab) {
  const showDesc = tab === "desc";
  tabDescBtn.classList.toggle("active", showDesc);
  tabDescBtn.setAttribute("aria-selected", String(showDesc));
  tabSubmissionsBtn.classList.toggle("active", !showDesc);
  tabSubmissionsBtn.setAttribute("aria-selected", String(!showDesc));
  problemContent.hidden = !showDesc;
  submissionsTabPanel.hidden = showDesc;
  if (!showDesc) loadSubmissionsHistory();
}

function switchTestTab(tab) {
  const showTestcase = tab === "testcase";
  tabTestcaseBtn.classList.toggle("active", showTestcase);
  tabTestcaseBtn.setAttribute("aria-selected", String(showTestcase));
  tabTestResultBtn.classList.toggle("active", !showTestcase);
  tabTestResultBtn.setAttribute("aria-selected", String(!showTestcase));
  testcaseTabPanel.hidden = !showTestcase;
  testResultTabPanel.hidden = showTestcase;
}

tabDescBtn.addEventListener("click", () => switchSolveTab("desc"));
tabSubmissionsBtn.addEventListener("click", () => switchSolveTab("submissions"));
tabTestcaseBtn.addEventListener("click", () => switchTestTab("testcase"));
tabTestResultBtn.addEventListener("click", () => switchTestTab("result"));

async function loadDetail(slug) {
  document.body.classList.add("is-solving");
  catalogView.hidden = true;
  detailView.hidden = false;
  detailError.hidden = true;
  solveLayout.hidden = false;
  switchSolveTab("desc");
  problemContent.innerHTML =
    '<p class="catalog-status" role="status">Đang tải đề bài…</p>';
  try {
    const response = await fetch(
      `/api/v1/problems/${encodeURIComponent(slug)}`,
    );
    if (response.status === 404) throw new Error("Không tìm thấy bài tập này.");
    if (!response.ok)
      throw new Error("Không tải được đề bài. Hãy thử lại sau.");
    renderDetail(await response.json());
    document.title = `${problemContent.querySelector("h1").textContent} · AlgoHub`;
  } catch (error) {
    solveLayout.hidden = true;
    detailError.textContent =
      error instanceof TypeError
        ? "Không kết nối được server."
        : error.message;
    detailError.hidden = false;
  }
}

function showRunResult(title, isOk, stdout, stderr) {
  switchTestTab("result");
  testResultEmpty.hidden = true;
  submitResultBox.hidden = true;
  runResultBox.hidden = false;
  runResultTitle.textContent = title;
  runResultTitle.className = isOk ? "run-result-title-ok" : "run-result-title-err";
  runResultOutput.textContent = stdout || (isOk ? "(không có output)" : "");
  runResultOutput.hidden = !stdout && !isOk;
  if (stderr) {
    runResultError.textContent = stderr;
    runResultError.hidden = false;
  } else {
    runResultError.textContent = "";
    runResultError.hidden = true;
  }
}

function renderSubmitResult(result) {
  switchTestTab("result");
  testResultEmpty.hidden = true;
  runResultBox.hidden = true;
  submitResultBox.hidden = false;
  submitVerdictBadge.textContent = verdictLabel(result.verdict);
  submitVerdictBadge.className = `verdict-badge verdict-${result.verdict}`;
  submitSummaryText.textContent =
    result.verdict === "compilation_error"
      ? `0 / ${result.total_count} test đạt`
      : `${result.passed_count} / ${result.total_count} test đạt · ${result.earned_score}/${result.total_score} điểm · ${result.runtime_ms} ms`;

  if (result.compile_message) {
    submitCompileError.textContent = result.compile_message;
    submitCompileError.hidden = false;
  } else {
    submitCompileError.textContent = "";
    submitCompileError.hidden = true;
  }

  submitTestResults.innerHTML = (result.results || [])
    .map((item) => {
      const statusText = verdictLabel(item.verdict);
      const label = item.is_hidden
        ? `Test ${item.ordinal} (Ẩn)`
        : `Test ${item.ordinal} (Mẫu)`;
      const detail = !item.is_hidden && item.verdict !== "accepted"
        ? `<div class="submit-test-diff">
            <div><span>Input:</span><pre>${escapeHtml(item.input)}</pre></div>
            <div><span>Output của bạn:</span><pre>${escapeHtml(item.actual_output || "(trống)")}</pre></div>
            <div><span>Đáp án:</span><pre>${escapeHtml(item.expected_output)}</pre></div>
            ${item.stderr ? `<div><span>Stderr:</span><pre class="run-result-stderr">${escapeHtml(item.stderr)}</pre></div>` : ""}
          </div>`
        : "";
      return `<div class="submit-test-item">
        <div class="submit-test-head">
          <span>${label}</span>
          <span class="verdict-badge verdict-${escapeHtml(item.verdict)}">${escapeHtml(statusText)}</span>
          <span class="submit-test-time">${item.runtime_ms} ms</span>
        </div>
        ${detail}
      </div>`;
    })
    .join("");
}

runCodeButton.addEventListener("click", async () => {
  if (!currentSlug) return;
  if (!isAuthenticated()) {
    window.location.replace("/login");
    return;
  }
  const code = getEditorCode();
  if (!code.trim()) {
    showRunResult("Mã nguồn trống", false, "", "Hãy nhập mã C++17 trước khi chạy.");
    return;
  }

  runCodeButton.disabled = true;
  submitCodeButton.disabled = true;
  runCodeButton.textContent = "Đang chạy…";
  showRunResult("Đang biên dịch và chạy…", true, "", "");
  runResultOutput.textContent = "";

  try {
    const response = await apiFetch(
      `/api/v1/problems/${encodeURIComponent(currentSlug)}/run`,
      {
        method: "POST",
        body: JSON.stringify({ code, input: runInput.value }),
      },
    );
    if (response.status === 401) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }

    const result = await response.json().catch(() => null);
    if (!result) {
      throw new Error(`Chạy thử thất bại (HTTP ${response.status}).`);
    }

    const kindLabels = {
      success: "Chạy thành công",
      compile_error: "Lỗi biên dịch",
      time_limit: "Quá thời gian (TLE)",
      runtime_error: "Lỗi thực thi",
      unavailable: "Sandbox chưa sẵn sàng",
      error: "Không chạy được",
    };
    let title = kindLabels[result.kind] || "Kết quả chạy";
    const sampleSelect = document.getElementById("sampleSelect");
    const activeExample = currentExamples[Number(sampleSelect.value)];
    const expected = activeExample ? activeExample.output.trim() : "";
    if (
      result.kind === "success" &&
      activeExample &&
      runInput.value === activeExample.input &&
      expected
    ) {
      const actual = (result.stdout || "").trim();
      title += actual === expected
        ? " · Khớp đầu ra mẫu"
        : " · Chưa khớp đầu ra mẫu";
    }
    showRunResult(
      title,
      result.kind === "success",
      result.stdout || "",
      result.stderr || "",
    );
  } catch (error) {
    showRunResult(
      "Không chạy được",
      false,
      "",
      error instanceof TypeError
        ? "Không kết nối được server."
        : error.message,
    );
  } finally {
    runCodeButton.disabled = false;
    submitCodeButton.disabled = false;
    runCodeButton.textContent = "Chạy";
  }
});

submitCodeButton.addEventListener("click", async () => {
  if (!currentSlug) return;
  if (!isAuthenticated()) {
    window.location.replace("/login");
    return;
  }
  const code = getEditorCode();
  if (!code.trim()) {
    showRunResult("Mã nguồn trống", false, "", "Hãy nhập mã trước khi nộp bài.");
    return;
  }

  runCodeButton.disabled = true;
  submitCodeButton.disabled = true;
  submitCodeButton.textContent = "Đang chấm…";
  switchTestTab("result");
  testResultEmpty.hidden = true;
  runResultBox.hidden = true;
  submitResultBox.hidden = false;
  submitVerdictBadge.textContent = "Đang chấm…";
  submitVerdictBadge.className = "verdict-badge";
  submitSummaryText.textContent = "Đang biên dịch và chạy bộ test…";
  submitCompileError.hidden = true;
  submitTestResults.replaceChildren();

  try {
    const response = await apiFetch(
      `/api/v1/problems/${encodeURIComponent(currentSlug)}/submit`,
      {
        method: "POST",
        body: JSON.stringify({ code }),
      },
    );
    if (response.status === 401) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }

    const data = await response.json().catch(() => null);
    if (!response.ok || !data) {
      throw new Error(
        data?.stderr || `Nộp bài thất bại (HTTP ${response.status}).`,
      );
    }

    renderSubmitResult(data);
    if (!submissionsTabPanel.hidden) {
      loadSubmissionsHistory();
    }
  } catch (error) {
    submitVerdictBadge.textContent = "Lỗi";
    submitVerdictBadge.className = "verdict-badge verdict-system_error";
    submitSummaryText.textContent =
      error instanceof TypeError
        ? "Không kết nối được server."
        : error.message;
  } finally {
    runCodeButton.disabled = false;
    submitCodeButton.disabled = false;
    submitCodeButton.textContent = "Nộp bài";
  }
});

filterForm.addEventListener("submit", (event) => {
  event.preventDefault();
  loadList(1);
});

document.getElementById("resetCode").addEventListener("click", () => {
  if (!confirm("Đặt lại mã nguồn về mẫu khởi tạo của bài?")) return;
  const code = starterCode();
  if (codeEditor) codeEditor.setValue(code);
  codeFallback.value = code;
  try {
    localStorage.removeItem(currentCodeKey);
  } catch {}
  if (isAuthenticated() && currentSlug) {
    saveCodeToServer(currentSlug, code);
  }
});

document.getElementById("logoutButton").addEventListener("click", async () => {
  try {
    await fetch("/api/v1/auth/logout", { method: "POST" });
  } catch {
    // Ignore logout errors
  }
  clearSession();
  window.location.replace("/login");
});

function setGuestHeader() {
  document.getElementById("headerUser").textContent = "";
  document.getElementById("manageProblemsLink").hidden = true;
  document.getElementById("accountLink").hidden = true;
  document.getElementById("logoutButton").hidden = true;
  document.getElementById("loginLink").hidden = false;
}

(async function init() {
  const match = window.location.pathname.match(/^\/problems\/([^/]+)\/?$/);
  const token = sessionStorage.getItem("algohub_access_token");
  const storedUser = sessionStorage.getItem("algohub_user");
  const expiresAt = Number(sessionStorage.getItem("algohub_expires_at"));

  if (!token || !storedUser) {
    if (!match) {
      window.location.replace("/login");
      return;
    }
    setGuestHeader();
    let slug;
    try {
      slug = decodeURIComponent(match[1]);
    } catch {
      slug = match[1];
    }
    loadDetail(slug);
    return;
  }

  if (expiresAt && Date.now() >= expiresAt) {
    const refreshed = await refreshAccessToken();
    if (!refreshed) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }
  }

  try {
    const user = JSON.parse(storedUser);
    document.getElementById("welcomeName").textContent =
      user.display_name || "bạn";
    document.getElementById("headerUser").textContent =
      user.display_name || user.email;
    if (["editor", "admin"].includes(user.role)) {
      document.getElementById("manageProblemsLink").hidden = false;
    }

    if (match) {
      let slug;
      try {
        slug = decodeURIComponent(match[1]);
      } catch {
        slug = match[1];
      }
      loadDetail(slug);
    } else {
      loadList(1);
    }
  } catch {
    clearSession();
    window.location.replace("/login");
  }
})();
