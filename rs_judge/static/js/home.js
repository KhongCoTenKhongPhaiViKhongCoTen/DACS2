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
const codeEditorHost = document.getElementById("codeEditor");
const codeFallback = document.getElementById("codeFallback");
const editorStatus = document.getElementById("editorStatus");
const runCodeButton = document.getElementById("runCodeButton");
const submitCodeButton = document.getElementById("submitCodeButton");
const judgeNotice = document.getElementById("judgeNotice");
const runInput = document.getElementById("runInput");
const testCaseTabs = document.getElementById("testCaseTabs");
const testCaseScrollArea = document.getElementById("testCaseScrollArea");
const sampleCaseHeader = document.getElementById("sampleCaseHeader");
const addTestCaseButton = document.getElementById("addTestCase");
const leetcodeCaseFields = document.getElementById("leetcodeCaseFields");
const namedLeetcodeCaseFields = document.getElementById(
  "namedLeetcodeCaseFields",
);
const namedCaseInputStatus = document.getElementById("namedCaseInputStatus");
const caseNumsInput = document.getElementById("caseNums");
const caseTargetInput = document.getElementById("caseTarget");
const rawCaseInputBlock = document.getElementById("rawCaseInputBlock");
const rawCaseInputHeading = document.getElementById("rawCaseInputHeading");
const toggleSourceModeButton = document.getElementById("toggleSourceMode");
const sampleSourceFooter = document.getElementById("sampleSourceFooter");
const caseInputStatus = document.getElementById("caseInputStatus");
const tabTestcaseBtn = document.getElementById("tabTestcaseBtn");
const tabTestResultBtn = document.getElementById("tabTestResultBtn");
const testcaseTabPanel = document.getElementById("testcaseTabPanel");
const testResultTabPanel = document.getElementById("testResultTabPanel");
const testResultEmpty = document.getElementById("testResultEmpty");
const runResultBox = document.getElementById("runResultBox");
const runResultTitle = document.getElementById("runResultTitle");
const runResultOutput = document.getElementById("runResultOutput");
const runResultExpectedBox = document.getElementById("runResultExpectedBox");
const runResultExpected = document.getElementById("runResultExpected");
const runResultError = document.getElementById("runResultError");
const submitResultBox = document.getElementById("submitResultBox");
const submitVerdictBadge = document.getElementById("submitVerdictBadge");
const submitSummaryText = document.getElementById("submitSummaryText");
const submitCompileError = document.getElementById("submitCompileError");
const submitTestResults = document.getElementById("submitTestResults");
const submitSourceDetails = document.getElementById("submitSourceDetails");
const submitSourceCode = document.getElementById("submitSourceCode");

const pageSize = 20;
let codeEditor = null;
let currentCodeKey = "";
let currentSlug = "";
let currentProblem = null;
let currentTestCases = [];
let selectedTestCaseIndex = 0;
let sourceMode = false;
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

function isIncompatibleLeetCodeDraft(problem, code) {
  return problem.judge_mode === "leetcode" && /\bint\s+main\s*\(/.test(code);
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
  if (!isAuthenticated() || !code.trim()) return false;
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
      return false;
    }
    editorStatus.textContent = response.ok
      ? "Đã lưu bản nháp trên tài khoản."
      : "Không lưu được lên server; đã lưu trên thiết bị.";
    return response.ok;
  } catch {
    editorStatus.textContent =
      "Không kết nối được server; đã lưu trên thiết bị.";
    return false;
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
  currentCodeKey = `algohub_code_${problem.slug}_${problem.judge_mode || "stdio"}`;

  let initialCode = starterCode();
  let replaceIncompatibleDraft = false;
  try {
    const localCode = localStorage.getItem(currentCodeKey);
    if (localCode) {
      if (isIncompatibleLeetCodeDraft(problem, localCode)) {
        replaceIncompatibleDraft = true;
      } else {
        initialCode = localCode;
      }
    }
  } catch {}

  const serverCode = await fetchSavedCode(problem.slug);
  if (serverCode) {
    if (isIncompatibleLeetCodeDraft(problem, serverCode)) {
      replaceIncompatibleDraft = true;
    } else {
      replaceIncompatibleDraft = false;
      initialCode = serverCode;
      try {
        localStorage.setItem(currentCodeKey, initialCode);
      } catch {}
    }
  }
  let draftStatus = "";
  if (replaceIncompatibleDraft) {
    if (isIncompatibleLeetCodeDraft(problem, initialCode)) {
      draftStatus =
        "Mẫu Solution LeetCode chưa hợp lệ; hãy báo editor kiểm tra cấu hình bài.";
    } else {
      try {
        localStorage.setItem(currentCodeKey, initialCode);
      } catch {}
      const saved = isAuthenticated()
        ? await saveCodeToServer(problem.slug, initialCode)
        : true;
      draftStatus = saved
        ? ""
        : "Đang dùng mẫu LeetCode; chưa thể cập nhật nháp trên tài khoản.";
    }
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

  currentTestCases = (problem.examples || []).map((example) =>
    createTestCase(problem, example, true),
  );
  if (!currentTestCases.length) {
    currentTestCases.push(
      createTestCase(problem, { input: "", output: "" }, false),
    );
  }
  selectedTestCaseIndex = 0;
  sourceMode = false;
  renderTestCaseTabs();
  renderTestCaseInput();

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
    editorStatus.textContent =
      draftStatus ||
      (isAuthenticated()
        ? "Đã sẵn sàng · Mã tự động lưu trên tài khoản."
        : "Mã được lưu trên thiết bị này.");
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

function isTwoSumLeetCode(problem) {
  return (
    problem?.judge_mode === "leetcode" &&
    (problem.slug === "two-sum" || /two[\s-]*sum/i.test(problem.title || ""))
  );
}

function parseTwoSumInput(input) {
  const text = String(input ?? "").trim();
  if (!text) return null;
  const inputParts = text.split(/\s+/);
  const count = Number(inputParts[0]);
  const target = Number(inputParts[1]);
  const nums = inputParts.slice(2).map(Number);

  if (
    !Number.isSafeInteger(count) ||
    count < 2 ||
    nums.length !== count ||
    !Number.isSafeInteger(target) ||
    !nums.every(Number.isSafeInteger)
  ) {
    return null;
  }
  return { nums, target };
}

function parseTwoSumSourceInput(input) {
  let match =
    /^\s*nums\s*=\s*\[([^\]]*)\]\s*,\s*target\s*=\s*([+-]?\d+)\s*$/i.exec(
      input,
    );
  if (!match) {
    match =
      /^\s*\[([^\]]*)\]\s*\r?\n\s*(?:target\s*=\s*)?([+-]?\d+)\s*$/i.exec(
        input,
      );
  }
  if (!match) return null;

  const values = match[1].split(",").map((value) => value.trim());
  const nums = values.map(Number);
  const target = Number(match[2]);
  if (
    values.some((value) => !value) ||
    nums.length < 2 ||
    !nums.every(Number.isSafeInteger) ||
    !Number.isSafeInteger(target)
  ) {
    return { error: "Mảng nums và target phải chứa các số nguyên hợp lệ." };
  }
  return { nums, target };
}

function parseLeetCodeNamedInput(input) {
  const lines = String(input ?? "")
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  if (!lines.length) return null;

  const fields = [];
  for (const line of lines) {
    const match = /^([a-z_]\w*)\s*=\s*(.+)$/i.exec(line);
    if (!match) return null;
    const value = match[2].trim();
    fields.push({
      name: match[1],
      value,
      isCollection: /^[\[{]/.test(value),
    });
  }
  return fields;
}

function namedLeetCodeFieldTemplate(problem) {
  if (problem?.judge_mode !== "leetcode" || isTwoSumLeetCode(problem)) {
    return null;
  }
  for (const example of problem.examples || []) {
    const fields = parseLeetCodeNamedInput(example.input);
    if (fields) {
      return fields.map(({ name, isCollection }) => ({
        name,
        value: "",
        isCollection,
      }));
    }
  }
  return null;
}

function formatNamedLeetCodeInput(fields) {
  return fields.map(({ name, value }) => `${name} = ${value.trim()}`).join("\n");
}

function formatTestCaseSource(testCase) {
  return `[${testCase.nums}]\n${testCase.target}`;
}

function formatAllTestCasesSource(testCases) {
  return testCases.map(formatTestCaseSource).join("\n");
}

function parseAllTestCasesSource(source) {
  const lines = String(source ?? "")
    .trim()
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  if (!lines.length || lines.length % 2 !== 0) {
    return {
      error: "Mỗi testcase cần một dòng nums và một dòng target.",
    };
  }

  const cases = [];
  for (let index = 0; index < lines.length; index += 2) {
    const parsed = parseTwoSumSourceInput(
      `${lines[index]}\n${lines[index + 1]}`,
    );
    if (!parsed || parsed.error) {
      return {
        error: parsed?.error || "Không đọc được danh sách testcase trong Source.",
      };
    }
    cases.push(parsed);
  }
  return { cases, error: null };
}

function updateTestCasesFromSource(parsedCases) {
  const previousCases = currentTestCases;
  currentTestCases = parsedCases.map((parsed, index) => {
    const input = `${parsed.nums.length} ${parsed.target}\n${parsed.nums.join(" ")}`;
    const sampleCase = previousCases.find(
      (testCase) =>
        testCase.isSample &&
        testCase.expectedInput.trim() === input.trim(),
    );
    const indexedCase = previousCases[index];
    const baseCase =
      sampleCase ||
      indexedCase ||
      createTestCase(currentProblem, { input: "", output: "" }, false);
    const nextCase = {
      ...baseCase,
      input,
      nums: parsed.nums.join(", "),
      target: String(parsed.target),
      structured: true,
    };
    nextCase.sourceText = formatTestCaseSource(nextCase);
    return nextCase;
  });
  selectedTestCaseIndex = Math.min(
    selectedTestCaseIndex,
    currentTestCases.length - 1,
  );
}

function formatNumsField(nums) {
  return `[${nums}]`;
}

function normalizeNumsField(value) {
  const text = value.trim();
  return text.startsWith("[") && text.endsWith("]")
    ? text.slice(1, -1).trim()
    : text;
}

function createTestCase(problem, example, isSample) {
  const input = String(example.input ?? "");
  const isTwoSumProblem = isTwoSumLeetCode(problem);
  const parsed = isTwoSumProblem ? parseTwoSumInput(input) : null;
  const namedFields =
    !isTwoSumProblem && problem?.judge_mode === "leetcode"
      ? parseLeetCodeNamedInput(input) ||
        (!input.trim() ? namedLeetCodeFieldTemplate(problem) : null)
      : null;
  const structured = isTwoSumProblem && (!isSample || Boolean(parsed));
  const testCase = {
    input,
    expectedInput: isSample ? input : "",
    output: String(example.output ?? ""),
    isSample,
    structured,
    namedFields,
    nums: parsed ? parsed.nums.join(", ") : "",
    target: parsed ? String(parsed.target) : "",
    sourceText: input,
  };
  if (structured) testCase.sourceText = formatTestCaseSource(testCase);
  return testCase;
}

function formatExampleForDisplay(problem, example) {
  if (!isTwoSumLeetCode(problem)) return example;

  const parsed = parseTwoSumInput(example.input);
  const indices = example.output.trim().split(/\s+/).map(Number);

  if (
    !parsed ||
    indices.length !== 2 ||
    !indices.every(
      (index) =>
        Number.isSafeInteger(index) &&
        index >= 0 &&
        index < parsed.nums.length,
    )
  ) {
    return example;
  }

  return {
    ...example,
    input: `nums = [${parsed.nums.join(", ")}], target = ${parsed.target}`,
    output: `[${indices.join(", ")}]`,
  };
}

function serializeRunInput(problem, input) {
  if (!isTwoSumLeetCode(problem)) {
    return { input, error: null };
  }

  const parsed = parseTwoSumSourceInput(input);
  if (parsed) {
    if (parsed.error) return { input: "", error: parsed.error };
    return {
      input: `${parsed.nums.length} ${parsed.target}\n${parsed.nums.join(" ")}`,
      error: null,
    };
  }
  return /^\s*(?:nums\s*=|\[)/i.test(input)
    ? {
        input: "",
        error: "Input không đúng dạng. Hãy nhập nums = [2, 7], target = 9.",
      }
    : { input, error: null };
}

function getActiveTestCase() {
  return currentTestCases[selectedTestCaseIndex] || null;
}

function renderTestCaseTabs() {
  testCaseTabs.replaceChildren();
  currentTestCases.forEach((_, index) => {
    const button = document.createElement("button");
    const selected = index === selectedTestCaseIndex;
    button.type = "button";
    button.className = "sample-case-tab";
    button.textContent = `Case ${index + 1}`;
    button.setAttribute("role", "tab");
    button.setAttribute("aria-selected", String(selected));
    button.tabIndex = selected ? 0 : -1;
    button.addEventListener("click", () => selectTestCase(index));
    button.addEventListener("keydown", (event) => {
      let nextIndex = index;
      if (event.key === "ArrowRight") {
        nextIndex = (index + 1) % currentTestCases.length;
      } else if (event.key === "ArrowLeft") {
        nextIndex =
          (index - 1 + currentTestCases.length) % currentTestCases.length;
      } else if (event.key === "Home") nextIndex = 0;
      else if (event.key === "End") nextIndex = currentTestCases.length - 1;
      else return;

      event.preventDefault();
      selectTestCase(nextIndex);
      testCaseTabs.querySelectorAll("button")[nextIndex]?.focus();
    });
    testCaseTabs.append(button);
  });
}

function renderNamedLeetCodeFields(fields) {
  namedLeetcodeCaseFields.replaceChildren();
  for (const field of fields) {
    const label = document.createElement("label");
    const title = document.createElement("span");
    title.textContent = `${field.name} =`;

    const isCollection =
      field.isCollection || /^[\[{]/.test(field.value.trim());
    const input = document.createElement(isCollection ? "textarea" : "input");
    input.value = field.value;
    input.spellcheck = false;
    input.setAttribute("aria-label", field.name);
    input.dataset.namedParameter = field.name;
    if (isCollection) {
      input.rows = 2;
    } else {
      input.type = "text";
    }

    label.append(title, input);
    namedLeetcodeCaseFields.append(label);
  }
}

function updateNamedLeetCodeTestCase() {
  const testCase = getActiveTestCase();
  if (!testCase?.namedFields) return;

  const fieldTypes = new Map(
    testCase.namedFields.map((field) => [field.name, field.isCollection]),
  );
  testCase.namedFields = [
    ...namedLeetcodeCaseFields.querySelectorAll("[data-named-parameter]"),
  ].map((input) => ({
    name: input.dataset.namedParameter,
    value: input.value.trim(),
    isCollection:
      fieldTypes.get(input.dataset.namedParameter) ||
      input instanceof HTMLTextAreaElement,
  }));
  testCase.input = formatNamedLeetCodeInput(testCase.namedFields);
  runInput.value = testCase.input;

  const isIncomplete = testCase.namedFields.some((field) => !field.value);
  namedCaseInputStatus.textContent = isIncomplete
    ? "Hãy điền đầy đủ các tham số của testcase."
    : "";
  namedCaseInputStatus.hidden = !isIncomplete;
}

function renderTestCaseInput() {
  const testCase = getActiveTestCase();
  if (!testCase) return;

  const twoSumStructured =
    isTwoSumLeetCode(currentProblem) && testCase.structured;
  const namedStructured = Boolean(testCase.namedFields?.length);
  sampleCaseHeader.hidden = twoSumStructured && sourceMode;
  leetcodeCaseFields.hidden = !twoSumStructured || sourceMode;
  namedLeetcodeCaseFields.hidden = !namedStructured;
  namedCaseInputStatus.hidden = true;
  rawCaseInputBlock.hidden =
    (twoSumStructured && !sourceMode) || namedStructured;
  toggleSourceModeButton.hidden = !twoSumStructured;
  sampleSourceFooter.hidden = !twoSumStructured;
  toggleSourceModeButton.setAttribute("aria-pressed", String(sourceMode));
  caseInputStatus.textContent = "";
  caseInputStatus.hidden = true;

  if (twoSumStructured) {
    caseNumsInput.value = formatNumsField(testCase.nums);
    caseTargetInput.value = testCase.target;
    rawCaseInputHeading.textContent = "Source";
    runInput.value = sourceMode
      ? formatAllTestCasesSource(currentTestCases)
      : testCase.sourceText;
  } else if (namedStructured) {
    renderNamedLeetCodeFields(testCase.namedFields);
    rawCaseInputHeading.textContent = "Source";
    runInput.value = testCase.input;
  } else {
    rawCaseInputHeading.textContent = "Đầu vào";
    runInput.value = testCase.input;
  }
  testCaseScrollArea.scrollTop = 0;
}

function selectTestCase(index) {
  if (index < 0 || index >= currentTestCases.length) return;
  selectedTestCaseIndex = index;
  sourceMode = false;
  renderTestCaseTabs();
  renderTestCaseInput();
  runResultBox.hidden = true;
  if (submitResultBox.hidden) testResultEmpty.hidden = false;
}

function addTestCase() {
  currentTestCases.push(
    createTestCase(currentProblem, { input: "", output: "" }, false),
  );
  sourceMode = false;
  selectTestCase(currentTestCases.length - 1);
  switchTestTab("testcase");
}

function updateStructuredTestCase() {
  const testCase = getActiveTestCase();
  if (!testCase?.structured) return;

  testCase.nums = normalizeNumsField(caseNumsInput.value);
  testCase.target = caseTargetInput.value.trim();
  testCase.sourceText = formatTestCaseSource(testCase);
  runInput.value = testCase.sourceText;

  const serialized = serializeRunInput(
    currentProblem,
    `nums = [${testCase.nums}], target = ${testCase.target}`,
  );
  testCase.input = serialized.error ? "" : serialized.input;
  caseInputStatus.textContent = serialized.error || "";
  caseInputStatus.hidden = !serialized.error;
}

function updateSourceTestCase() {
  const activeCase = getActiveTestCase();
  if (!activeCase) return;
  if (!isTwoSumLeetCode(currentProblem) || !sourceMode) {
    if (!activeCase.structured) activeCase.input = runInput.value;
    return;
  }

  const parsed = parseAllTestCasesSource(runInput.value);
  caseInputStatus.textContent = parsed.error || "";
  caseInputStatus.hidden = !parsed.error;
  if (!parsed.error) updateTestCasesFromSource(parsed.cases);
}

function toggleSourceMode() {
  const testCase = getActiveTestCase();
  if (!testCase?.structured) return;

  if (!sourceMode) {
    updateStructuredTestCase();
    sourceMode = true;
    renderTestCaseInput();
    return;
  }

  const parsed = parseAllTestCasesSource(runInput.value);
  if (parsed.error) {
    caseInputStatus.textContent = parsed.error;
    caseInputStatus.hidden = false;
    return;
  }
  updateTestCasesFromSource(parsed.cases);
  sourceMode = false;
  renderTestCaseTabs();
  renderTestCaseInput();
}

function getSerializedActiveTestInput() {
  const activeCase = getActiveTestCase();
  if (!activeCase) {
    return { input: "", error: "Chưa có testcase để chạy." };
  }

  if (activeCase.namedFields?.length) {
    updateNamedLeetCodeTestCase();
    if (activeCase.namedFields.some((field) => !field.value)) {
      return {
        input: "",
        error: "Hãy điền đầy đủ các tham số của testcase.",
      };
    }
    return serializeRunInput(currentProblem, activeCase.input);
  }

  if (isTwoSumLeetCode(currentProblem) && activeCase.structured) {
    let nums;
    let target;
    if (sourceMode) {
      const parsed = parseAllTestCasesSource(runInput.value);
      if (parsed.error) return { input: "", error: parsed.error };
      const selectedCase = parsed.cases[selectedTestCaseIndex];
      if (!selectedCase) {
        return { input: "", error: "Không tìm thấy testcase đang chọn." };
      }
      nums = selectedCase.nums;
      target = selectedCase.target;
    } else {
      const parsed = parseTwoSumSourceInput(
        `nums = [${normalizeNumsField(caseNumsInput.value)}], target = ${caseTargetInput.value}`,
      );
      if (!parsed || parsed.error) {
        return {
          input: "",
          error:
            parsed?.error ||
            "Input không đúng dạng. Hãy nhập nums = [2, 7], target = 9.",
        };
      }
      nums = parsed.nums;
      target = parsed.target;
    }

    return serializeRunInput(
      currentProblem,
      `nums = [${nums.join(", ")}], target = ${target}`,
    );
  }

  return serializeRunInput(currentProblem, runInput.value);
}

function renderDetail(problem) {
  const isLeetCode = problem.judge_mode === "leetcode";
  const tags = problem.tags.length
    ? `<ul class="problem-tags" aria-label="Chủ đề">${problem.tags.map((tag) => `<li>${escapeHtml(tag)}</li>`).join("")}</ul>`
    : "";
  const examples = problem.examples
    .map(
      (example, index) => {
        const displayExample = formatExampleForDisplay(problem, example);
        return `<section class="example-block">
      <h3>Ví dụ ${index + 1}</h3>
      <div class="example-columns">
        <div><h4>Đầu vào</h4><pre>${escapeHtml(displayExample.input)}</pre></div>
        <div><h4>Đầu ra</h4><pre>${escapeHtml(displayExample.output)}</pre></div>
      </div>
      ${example.explanation ? `<p>${isLeetCode ? "<strong>Giải thích:</strong> " : ""}${escapeHtml(example.explanation)}</p>` : ""}
    </section>`;
      },
    )
    .join("");
  const inputOutputSections = isLeetCode
    ? ""
    : `<section class="statement-section"><h2>Đầu vào</h2><pre class="statement-text">${escapeHtml(problem.input_description)}</pre></section>
  <section class="statement-section"><h2>Đầu ra</h2><pre class="statement-text">${escapeHtml(problem.output_description)}</pre></section>`;

  document.getElementById("solveProblemTitle").textContent = problem.title;
  problemContent.innerHTML = `<header class="problem-detail-heading">
    <span class="difficulty difficulty-${escapeHtml(problem.difficulty)}">${escapeHtml(difficultyLabel(problem.difficulty))}</span>
    <h1>${escapeHtml(problem.title)}</h1>
    ${tags}
    <p class="problem-limits">Thời gian ${escapeHtml(problem.time_limit_ms)} ms <span aria-hidden="true">·</span> Bộ nhớ ${escapeHtml(problem.memory_limit_mb)} MB</p>
  </header>
  <section class="statement-section"><h2>Đề bài</h2><pre class="statement-text">${escapeHtml(problem.statement_md)}</pre></section>
  ${inputOutputSections}
  ${examples ? `<section class="statement-section"><h2>Ví dụ</h2>${examples}</section>` : ""}
  <section class="statement-section"><h2>Giới hạn</h2><pre class="statement-text">${escapeHtml(problem.constraints_md)}</pre></section>`;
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
        (item) => `<button class="submission-history-row" type="button" data-submission-id="${item.id}" aria-label="Xem chi tiết lần nộp lúc ${escapeHtml(item.created_at)}">
        <span class="verdict-badge verdict-${escapeHtml(item.verdict || "unknown")}">${escapeHtml(verdictLabel(item.verdict))}</span>
        <span class="submission-meta">${item.runtime_ms != null ? `${item.runtime_ms} ms` : "—"}</span>
        <span class="submission-time">${escapeHtml(item.created_at)} UTC</span>
      </button>`,
      )
      .join("");
  } catch (error) {
    submissionsStatus.textContent = error.message;
  }
}

submissionsList.addEventListener("click", async (event) => {
  if (!(event.target instanceof Element)) return;
  const row = event.target.closest("[data-submission-id]");
  if (!row) return;

  const submissionId = row.dataset.submissionId;
  if (!submissionId) return;
  submissionsStatus.textContent = "Đang tải chi tiết lần nộp…";

  try {
    const response = await apiFetch(
      `/api/v1/submissions/${encodeURIComponent(submissionId)}`,
    );
    if (response.status === 401) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }
    if (!response.ok) {
      throw new Error(`Không tải được chi tiết lần nộp (HTTP ${response.status}).`);
    }

    const result = await response.json();
    submissionsStatus.textContent = "Đang xem chi tiết lần nộp đã chọn.";
    renderSubmitResult(result);
  } catch (error) {
    submissionsStatus.textContent = error.message;
  }
});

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
addTestCaseButton.addEventListener("click", addTestCase);
caseNumsInput.addEventListener("input", updateStructuredTestCase);
caseTargetInput.addEventListener("input", updateStructuredTestCase);
namedLeetcodeCaseFields.addEventListener("input", updateNamedLeetCodeTestCase);
runInput.addEventListener("input", updateSourceTestCase);
toggleSourceModeButton.addEventListener("click", toggleSourceMode);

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

function showRunResult(title, isOk, stdout, stderr, expectedOutput = null) {
  switchTestTab("result");
  testResultEmpty.hidden = true;
  submitResultBox.hidden = true;
  runResultBox.hidden = false;
  runResultTitle.textContent = title;
  runResultTitle.className = isOk ? "run-result-title-ok" : "run-result-title-err";
  runResultOutput.textContent = stdout
    ? formatRunOutput(stdout)
    : isOk
      ? "(không có output)"
      : "";
  runResultOutput.hidden = !stdout && !isOk;
  runResultOutput.classList.toggle(
    "run-result-output-err",
    !isOk && Boolean(stdout),
  );
  runResultExpectedBox.hidden = expectedOutput === null;
  runResultExpected.textContent = expectedOutput
    ? formatRunOutput(expectedOutput)
    : "";
  if (stderr) {
    runResultError.textContent = stderr;
    runResultError.hidden = false;
  } else {
    runResultError.textContent = "";
    runResultError.hidden = true;
  }
}

function parseTwoSumOutput(output) {
  const values = output.trim().split(/\s+/).map(Number);
  return values.length === 2 && values.every(Number.isSafeInteger)
    ? values
    : null;
}

function formatRunOutput(output) {
  if (
    currentProblem?.judge_mode === "leetcode" &&
    currentProblem.slug === "two-sum"
  ) {
    const indices = parseTwoSumOutput(output);
    if (indices) return `[${indices.join(", ")}]`;
  }
  return output.trim();
}

function runOutputMatches(actual, expected) {
  if (
    currentProblem?.judge_mode === "leetcode" &&
    currentProblem.slug === "two-sum"
  ) {
    const actualIndices = parseTwoSumOutput(actual)?.sort((a, b) => a - b);
    const expectedIndices = parseTwoSumOutput(expected)?.sort((a, b) => a - b);
    if (!actualIndices || !expectedIndices) return false;
    return (
      actualIndices[0] === expectedIndices[0] &&
      actualIndices[1] === expectedIndices[1]
    );
  }
  return actual.trim() === expected.trim();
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

  submitSourceDetails.hidden = !result.source_code;
  submitSourceCode.textContent = result.source_code || "";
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

  const activeTestCase = getActiveTestCase();
  const serializedInput = getSerializedActiveTestInput();
  if (serializedInput.error) {
    showRunResult("Input không hợp lệ", false, "", serializedInput.error);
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
        body: JSON.stringify({ code, input: serializedInput.input }),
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
    const expected = activeTestCase?.output.trim() || "";
    const isSampleInput = Boolean(
      activeTestCase?.isSample &&
        serializedInput.input.trim() === activeTestCase.expectedInput.trim() &&
        expected,
    );
    let outputMatches = result.kind === "success";
    if (result.kind === "success" && isSampleInput) {
      outputMatches = runOutputMatches(result.stdout || "", expected);
      title += outputMatches
        ? " · Khớp đầu ra mẫu"
        : " · Chưa khớp đầu ra mẫu";
    }
    showRunResult(
      title,
      outputMatches,
      result.stdout || "",
      result.stderr || "",
      isSampleInput ? expected : null,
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

    let data = await response.json().catch(() => null);
    if (!response.ok || !data) {
      throw new Error(
        data?.stderr || `Nộp bài thất bại (HTTP ${response.status}).`,
      );
    }

    if (response.status === 202 && data.submission_id) {
      let submission = data;
      for (let attempt = 0; attempt < 120; attempt += 1) {
        await new Promise((resolve) => window.setTimeout(resolve, 1000));
        const pollResponse = await apiFetch(
          `/api/v1/submissions/${encodeURIComponent(data.submission_id)}`,
        );
        if (!pollResponse.ok) {
          throw new Error(`Không lấy được trạng thái nộp bài (HTTP ${pollResponse.status}).`);
        }
        submission = await pollResponse.json();
        if (submission.status === "finished" || submission.status === "cancelled") {
          break;
        }
        submitSummaryText.textContent = submission.status === "running"
          ? "Đang chạy bộ test…"
          : "Bài nộp đang chờ trong hàng đợi…";
      }
      if (submission.status !== "finished" && submission.status !== "cancelled") {
        throw new Error("Bài nộp chưa hoàn tất trong thời gian chờ.");
      }
      data = submission;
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
  document.getElementById("manageUsersLink").hidden = true;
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
    document.getElementById("headerUser").textContent =
      user.display_name || user.email;
    if (["editor", "admin"].includes(user.role)) {
      document.getElementById("manageProblemsLink").hidden = false;
    }
    if (user.role === "admin") {
      document.getElementById("manageUsersLink").hidden = false;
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
