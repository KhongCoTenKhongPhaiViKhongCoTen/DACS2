const listView = document.getElementById("authorListView");
const listMain = document.getElementById("authorMainList");
const formView = document.getElementById("authorMainForm");
const form = document.getElementById("problemForm");
const listStatus = document.getElementById("authorListStatus");
const formStatus = document.getElementById("authorFormStatus");
const saveToast = document.getElementById("saveToast");
const exampleList = document.getElementById("exampleList");
const testList = document.getElementById("testList");
const testTabs = document.getElementById("testTabs");
const testListEmpty = document.getElementById("testListEmpty");
const judgeModeSelect = document.getElementById("judgeMode");
const rightColumn = document.getElementById("rightColumn");
const starterCodeInput = document.getElementById("starterCodeInput");
const driverCodeInput = document.getElementById("driverCodeInput");
const codeEditorHost = document.getElementById("codeEditor");
const codeFilePath = document.getElementById("codeFilePath");
const codeFileButtons = [
  ...document.querySelectorAll("[data-code-file]"),
];
const importTestFilesInput = document.getElementById("importTestFiles");
const importTestFilesBtn = document.getElementById("importTestFilesBtn");
const testDropzone = document.getElementById("testDropzone");
const statementEditor = document.getElementById("statementEditor");
const statementFallback = document.getElementById("statementFallback");
const monacoStatus = document.getElementById("monacoStatus");
const saveButton = document.getElementById("saveDraft");
const publishButton = document.getElementById("publishProblem");
const archiveButton = document.getElementById("archiveProblem");
let problemId =
  window.location.pathname.match(/^\/admin\/problems\/(\d+)\/edit\/?$/)?.[1] ||
  null;
let version = null;
let editor = null;
let codeEditor = null;
let activeCodeFile = "solution";
let editorReady = Promise.resolve(null);
let selectedTestIndex = 0;
let saveToastTimer = null;

function showSaveToast(message, kind, duration = 0) {
  clearTimeout(saveToastTimer);
  saveToast.dataset.kind = kind;
  saveToast.textContent = message;
  saveToast.hidden = false;
  if (duration > 0) {
    saveToastTimer = setTimeout(() => {
      saveToast.hidden = true;
    }, duration);
  }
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

function clearSession() {
  for (const key of [
    "algohub_access_token",
    "algohub_refresh_token",
    "algohub_user",
    "algohub_expires_at",
  ]) {
    sessionStorage.removeItem(key);
  }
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
  let token = sessionStorage.getItem("algohub_access_token");
  if (!token) {
    window.location.replace("/login");
    throw new Error("Bạn cần đăng nhập để quản lý bài tập.");
  }
  const send = () =>
    fetch(url, {
      ...options,
      headers: {
        "Content-Type": "application/json",
        ...options.headers,
        Authorization: `Bearer ${token}`,
      },
    });
  let response = await send();
  if (response.status === 401 && (await refreshAccessToken())) {
    token = sessionStorage.getItem("algohub_access_token");
    response = await send();
  }
  if (response.status === 401) {
    clearSession();
    window.location.replace("/login?expired=1");
  }
  return response;
}

function initializeMonaco() {
  editorReady = (async () => {
    const base = "https://cdn.jsdelivr.net/npm/monaco-editor@0.52.2/min/";
    try {
      if (!window.require) {
        await new Promise((resolve, reject) => {
          const script = document.createElement("script");
          script.src = `${base}vs/loader.js`;
          script.onload = resolve;
          script.onerror = reject;
          document.head.append(script);
        });
      }
      window.MonacoEnvironment = {
        getWorkerUrl: () =>
          `data:text/javascript;charset=utf-8,${encodeURIComponent(`importScripts('${base}vs/base/worker/workerMain.js');`)}`,
      };
      window.require.config({ paths: { vs: `${base}vs` } });
      await new Promise((resolve, reject) => {
        window.require(["vs/editor/editor.main"], resolve, reject);
      });
      editor = window.monaco.editor.create(statementEditor, {
        value: statementFallback.value,
        language: "markdown",
        theme: "vs",
        automaticLayout: true,
        minimap: { enabled: false },
        fontSize: 14,
        scrollBeyondLastLine: false,
        wordWrap: "on",
      });
      statementFallback.hidden = true;
      statementFallback.required = false;
      editor.onDidChangeModelContent(renderPublishReadiness);
      codeEditor = window.monaco.editor.create(codeEditorHost, {
        value: starterCodeInput.value || DEFAULT_STARTER_CODE,
        language: "cpp",
        theme: "vs-dark",
        automaticLayout: true,
        minimap: { enabled: false },
        fontSize: 14,
        scrollBeyondLastLine: false,
        scrollbar: {
          vertical: "visible",
          horizontal: "auto",
          alwaysConsumeMouseWheel: true,
        },
        tabSize: 4,
      });
      codeEditor.onDidChangeModelContent(syncActiveCodeInput);
      updateCodeEditorVisibility();
      monacoStatus.textContent = "Soạn đề bằng Markdown.";
      return editor;
    } catch {
      statementEditor.hidden = true;
      statementFallback.hidden = false;
      codeEditorHost.hidden = true;
      updateCodeEditorVisibility();
      monacoStatus.textContent =
        "Không tải được Monaco; có thể soạn đề và mã nguồn bằng ô văn bản.";
      return null;
    }
  })();
  return editorReady;
}

function createField(labelText, key, value = "", isTextarea = true) {
  const label = document.createElement("label");
  label.className = "repeat-field";
  label.append(document.createTextNode(labelText));
  const input = document.createElement(isTextarea ? "textarea" : "input");
  input.dataset.field = key;
  if (isTextarea) {
    input.rows = 3;
  } else {
    input.type = "number";
    input.min = "0";
    input.value = value ?? 0;
  }
  if (isTextarea) input.value = value ?? "";
  label.append(input);
  return label;
}

function addExample(example = {}) {
  const item = document.createElement("article");
  item.className = "author-repeat-item";
  item.innerHTML =
    '<div class="repeat-heading"><strong>Ví dụ</strong><button class="text-button" type="button" data-remove>Xóa</button></div><div class="author-fields author-fields-two"></div>';
  const fields = item.querySelector(".author-fields");
  fields.append(
    createField("Đầu vào", "input", example.input),
    createField("Đầu ra", "output", example.output),
    createField(
      "Giải thích (không bắt buộc)",
      "explanation",
      example.explanation || "",
    ),
  );
  item
    .querySelector("[data-remove]")
    .addEventListener("click", () => item.remove());
  exampleList.append(item);
}

const DEFAULT_STARTER_CODE = `class Solution {
public:
    int sum(int a, int b) {
        
    }
};`;

const DEFAULT_DRIVER_CODE = `#include <bits/stdc++.h>
using namespace std;

#include "Solution.cpp"

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int a, b;
    if (!(cin >> a >> b)) return 1;
    Solution solution;
    cout << solution.sum(a, b) << '\\n';
    return 0;
}`;

function toggleLeetcodeWorkspace() {
  rightColumn.classList.toggle(
    "is-code-hidden",
    judgeModeSelect.value !== "leetcode",
  );
}

function activeCodeInput() {
  return activeCodeFile === "driver" ? driverCodeInput : starterCodeInput;
}

function syncActiveCodeInput() {
  if (codeEditor) activeCodeInput().value = codeEditor.getValue();
}

function updateCodeEditorVisibility() {
  const hasCodeEditor = Boolean(codeEditor);
  codeEditorHost.hidden = !hasCodeEditor;
  starterCodeInput.hidden =
    hasCodeEditor || activeCodeFile !== "solution";
  driverCodeInput.hidden = hasCodeEditor || activeCodeFile !== "driver";
}

function updateCodeFileSelection() {
  const fileName =
    activeCodeFile === "driver" ? "main.cpp" : "Solution.cpp";
  for (const button of codeFileButtons) {
    const selected = button.dataset.codeFile === activeCodeFile;
    button.classList.toggle("active", selected);
    button.setAttribute("aria-pressed", String(selected));
  }
  codeFilePath.textContent =
    `Solution/problems/${problemId || "new"}/${fileName}`;
  codeEditorHost.setAttribute("aria-label", `Nội dung ${fileName}`);
}

function selectCodeFile(file) {
  syncActiveCodeInput();
  activeCodeFile = file;
  updateCodeFileSelection();
  if (codeEditor) codeEditor.setValue(activeCodeInput().value);
  updateCodeEditorVisibility();
}

function formatBytes(text) {
  const bytes = new TextEncoder().encode(text || "").length;
  if (bytes < 1024) return `${bytes} B`;
  return `${(bytes / 1024).toFixed(1)} KB`;
}

function createTestPane(labelText, key, value, fileAccept) {
  const pane = document.createElement("div");
  pane.className = "test-file-pane";

  const bar = document.createElement("div");
  bar.className = "test-file-pane-bar";
  const fileName = document.createElement("span");
  fileName.className = "test-file-pane-name";
  fileName.dataset.paneName = key;
  const meta = document.createElement("div");
  meta.className = "test-file-pane-meta";
  const sizeBadge = document.createElement("span");
  sizeBadge.className = "test-file-size";
  sizeBadge.textContent = formatBytes(value);

  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = fileAccept;
  fileInput.hidden = true;

  const uploadBtn = document.createElement("button");
  uploadBtn.type = "button";
  uploadBtn.className = "test-file-upload-btn";
  uploadBtn.textContent = "Nạp file";
  uploadBtn.addEventListener("click", () => fileInput.click());

  meta.append(sizeBadge, uploadBtn, fileInput);
  bar.append(fileName, meta);

  const textarea = document.createElement("textarea");
  textarea.dataset.field = key;
  textarea.rows = 12;
  textarea.spellcheck = false;
  textarea.value = value ?? "";
  textarea.setAttribute("aria-label", labelText);
  textarea.addEventListener("input", () => {
    sizeBadge.textContent = formatBytes(textarea.value);
  });

  fileInput.addEventListener("change", async () => {
    const file = fileInput.files?.[0];
    if (!file) return;
    textarea.value = (await file.text()).replace(/\r\n/g, "\n");
    sizeBadge.textContent = formatBytes(textarea.value);
    renderPublishReadiness();
    fileInput.value = "";
  });

  pane.append(bar, textarea);
  return pane;
}

function updateTestSelection() {
  const items = [...testList.querySelectorAll(".test-file-card")];
  testTabs.hidden = items.length === 0;
  testListEmpty.hidden = items.length > 0;
  items.forEach((item, index) => {
    const selected = index === selectedTestIndex;
    item.hidden = !selected;
    const tab = testTabs.querySelector(`[data-test-index="${index}"]`);
    if (!tab) return;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
  });
}

function renderTestTabs() {
  const items = [...testList.querySelectorAll(".test-file-card")];
  selectedTestIndex = Math.max(
    0,
    Math.min(selectedTestIndex, items.length - 1),
  );
  testTabs.replaceChildren();
  items.forEach((item, index) => {
    const tabId = `test-tab-${index + 1}`;
    item.id = `test-panel-${index + 1}`;
    item.setAttribute("role", "tabpanel");
    item.setAttribute("aria-labelledby", tabId);
    item.tabIndex = 0;

    const tab = document.createElement("button");
    tab.id = tabId;
    tab.type = "button";
    tab.className = "test-selector-tab";
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", item.id);
    tab.dataset.testIndex = String(index);
    tab.textContent = `Test ${index + 1}`;
    tab.addEventListener("click", () => {
      selectedTestIndex = index;
      updateTestSelection();
    });
    testTabs.append(tab);
  });
  updateTestSelection();
}

testTabs.addEventListener("keydown", (event) => {
  if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
  const tabs = [...testTabs.querySelectorAll('[role="tab"]')];
  const currentIndex = tabs.indexOf(event.target);
  if (currentIndex < 0 || tabs.length < 2) return;
  event.preventDefault();
  const direction = event.key === "ArrowRight" ? 1 : -1;
  const nextIndex = (currentIndex + direction + tabs.length) % tabs.length;
  tabs[nextIndex].focus();
  tabs[nextIndex].click();
});

function addTest(test = {}) {
  const item = document.createElement("article");
  item.className = "author-repeat-item test-file-card";
  item.innerHTML =
    '<div class="repeat-heading"><strong data-test-title>Test</strong><span class="test-file-private" data-test-visibility></span><button class="text-button" type="button" data-remove>Xóa test</button></div><div class="author-fields author-fields-two test-file-panes"></div><div class="test-case-footer"><label class="test-visibility"><input data-field="is_hidden" type="checkbox" checked> Test ẩn · người học không xem được</label><label class="test-score">Điểm<input data-field="score" type="number" min="0" value="0"></label></div>';
  const fields = item.querySelector(".test-file-panes");
  fields.append(
    createTestPane("Đầu vào (.in)", "input", test.input, ".in,.inp,.txt"),
    createTestPane(
      "Đầu ra mong đợi (.out)",
      "expected_output",
      test.expected_output,
      ".out,.ans,.txt",
    ),
  );
  item.querySelector("[data-field=is_hidden]").checked =
    test.is_hidden !== false;
  item.querySelector("[data-field=score]").value = test.score ?? 0;
  item.querySelector("[data-remove]").addEventListener("click", () => {
    const items = [...testList.querySelectorAll(".test-file-card")];
    const removedIndex = items.indexOf(item);
    item.remove();
    if (removedIndex < selectedTestIndex) {
      selectedTestIndex -= 1;
    } else if (removedIndex === selectedTestIndex) {
      const remainingCount = testList.querySelectorAll(".test-file-card").length;
      selectedTestIndex =
        remainingCount > 0 ? Math.min(removedIndex, remainingCount - 1) : 0;
    }
    renderTestTabs();
    const selectedTab = testTabs.querySelector(
      `[data-test-index="${selectedTestIndex}"]`,
    );
    if (selectedTab) {
      selectedTab.focus();
    } else {
      document.getElementById("addTest").focus();
    }
    refreshTestFileNames();
    renderPublishReadiness();
  });
  item
    .querySelector("[data-field=is_hidden]")
    .addEventListener("change", refreshTestFileNames);
  testList.append(item);
  selectedTestIndex = testList.querySelectorAll(".test-file-card").length - 1;
  renderTestTabs();
  refreshTestFileNames();
}

function refreshTestFileNames() {
  const ver = version || 1;
  [...testList.querySelectorAll(".test-file-card")].forEach((item, index) => {
    const number = String(index + 1).padStart(2, "0");
    item.querySelector("[data-test-title]").textContent = `Test ${index + 1}`;
    const inName = `tests/v${ver}/${number}.in`;
    const outName = `tests/v${ver}/${number}.out`;
    const inLabel = `${number}.in`;
    const outLabel = `${number}.out`;
    const inputName = item.querySelector('[data-pane-name="input"]');
    inputName.textContent = inLabel;
    inputName.title = inName;
    item
      .querySelector('[data-field="input"]')
      .setAttribute("aria-label", `Tệp ${inName}`);
    const outputName = item.querySelector(
      '[data-pane-name="expected_output"]',
    );
    outputName.textContent = outLabel;
    outputName.title = outName;
    item
      .querySelector('[data-field="expected_output"]')
      .setAttribute("aria-label", `Tệp ${outName}`);
    item.querySelector("[data-test-visibility]").textContent = item.querySelector(
      "[data-field=is_hidden]",
    ).checked
      ? "Ẩn"
      : "Public";
  });
}

async function importTestFiles(fileList) {
  const files = [...fileList];
  if (!files.length) return;

  const groups = new Map();
  for (const file of files) {
    const match = file.name.match(/^(.+)\.(in|inp|out|ans|txt)$/i);
    if (!match) continue;
    const stem = match[1];
    const ext = match[2].toLowerCase();
    const entry = groups.get(stem) || { stem, input: "", expected_output: "" };
    const text = (await file.text()).replace(/\r\n/g, "\n");
    if (ext === "in" || ext === "inp") {
      entry.input = text;
    } else if (ext === "out" || ext === "ans") {
      entry.expected_output = text;
    } else if (!entry.input) {
      entry.input = text;
    } else {
      entry.expected_output = text;
    }
    groups.set(stem, entry);
  }

  const sorted = [...groups.values()].sort((a, b) =>
    a.stem.localeCompare(b.stem, undefined, { numeric: true }),
  );
  if (!sorted.length) {
    formStatus.textContent =
      "Không nhận diện được tệp .in/.inp/.out/.ans/.txt nào.";
    return;
  }

  // Nếu chỉ có 1 test mặc định đang trống hoàn toàn thì xóa bỏ trước khi nạp từ file.
  const cards = [...testList.querySelectorAll(".test-file-card")];
  if (
    cards.length === 1 &&
    !cards[0].querySelector('[data-field="input"]').value.trim() &&
    !cards[0].querySelector('[data-field="expected_output"]').value.trim()
  ) {
    cards[0].remove();
  }
  const firstImportedIndex = testList.querySelectorAll(".test-file-card").length;

  for (const pair of sorted) {
    addTest({
      input: pair.input,
      expected_output: pair.expected_output,
      is_hidden: true,
      score: 10,
    });
  }
  selectedTestIndex = firstImportedIndex;
  renderTestTabs();
  renderPublishReadiness();
  formStatus.textContent = `Đã nạp ${sorted.length} test từ tệp.`;
}
function setForm(data = {}) {
  document.getElementById("slug").value = data.slug || "";
  document.getElementById("title").value = data.title || "";
  document.getElementById("difficulty").value = data.difficulty || "beginner";
  document.getElementById("timeLimit").value = data.time_limit_ms || 1000;
  document.getElementById("memoryLimit").value = data.memory_limit_mb || 128;
  document.getElementById("tags").value = (data.tags || []).join(", ");
  judgeModeSelect.value = data.judge_mode || "leetcode";
  starterCodeInput.value = data.starter_code || DEFAULT_STARTER_CODE;
  driverCodeInput.value = data.driver_code || DEFAULT_DRIVER_CODE;
  activeCodeFile = "solution";
  updateCodeFileSelection();
  if (codeEditor) codeEditor.setValue(starterCodeInput.value);
  updateCodeEditorVisibility();
  toggleLeetcodeWorkspace();
  document.getElementById("inputDescription").value =
    data.input_description || "";
  document.getElementById("outputDescription").value =
    data.output_description || "";
  document.getElementById("constraints").value = data.constraints_md || "";
  statementFallback.value = data.statement_md || "";
  if (editor) editor.setValue(statementFallback.value);
  exampleList.replaceChildren();
  testList.replaceChildren();
  testTabs.replaceChildren();
  selectedTestIndex = 0;
  (data.examples || []).forEach(addExample);
  (data.test_cases || []).forEach(addTest);
  if (!exampleList.children.length) addExample();
  if (!testList.children.length) addTest();
  selectedTestIndex = 0;
  renderTestTabs();
  renderPublishReadiness();
}

function readForm() {
  syncActiveCodeInput();
  return {
    slug: document.getElementById("slug").value.trim(),
    title: document.getElementById("title").value.trim(),
    difficulty: document.getElementById("difficulty").value,
    time_limit_ms: Number(document.getElementById("timeLimit").value),
    memory_limit_mb: Number(document.getElementById("memoryLimit").value),
    judge_mode: judgeModeSelect.value,
    starter_code:
      judgeModeSelect.value === "leetcode" ? starterCodeInput.value : null,
    driver_code:
      judgeModeSelect.value === "leetcode" ? driverCodeInput.value : null,
    tags: document
      .getElementById("tags")
      .value.split(",")
      .map((tag) => tag.trim())
      .filter(Boolean),
    statement_md: editor ? editor.getValue() : statementFallback.value,
    input_description: document.getElementById("inputDescription").value.trim(),
    output_description: document
      .getElementById("outputDescription")
      .value.trim(),
    constraints_md: document.getElementById("constraints").value.trim(),
    examples: [...exampleList.querySelectorAll(".author-repeat-item")].map(
      (item) => ({
        input: item.querySelector('[data-field="input"]').value,
        output: item.querySelector('[data-field="output"]').value,
        explanation:
          item.querySelector('[data-field="explanation"]').value || null,
      }),
    ),
    test_cases: [...testList.querySelectorAll(".author-repeat-item")].map(
      (item) => ({
        input: item.querySelector('[data-field="input"]').value,
        expected_output: item.querySelector('[data-field="expected_output"]')
          .value,
        is_hidden: item.querySelector('[data-field="is_hidden"]').checked,
        score: Number(item.querySelector('[data-field="score"]').value || 0),
      }),
    ),
  };
}

function renderPublishReadiness() {
  const statement = editor ? editor.getValue() : statementFallback.value;
  const ready = {
    statement:
      Boolean(statement.trim()) &&
      Boolean(document.getElementById("inputDescription").value.trim()) &&
      Boolean(document.getElementById("outputDescription").value.trim()) &&
      Boolean(document.getElementById("constraints").value.trim()),
    example: [...exampleList.querySelectorAll(".author-repeat-item")].some(
      (item) =>
        item.querySelector('[data-field="input"]').value.trim() &&
        item.querySelector('[data-field="output"]').value.trim(),
    ),
    "hidden-test": [...testList.querySelectorAll(".author-repeat-item")].some(
      (item) =>
        item.querySelector('[data-field="is_hidden"]').checked &&
        item.querySelector('[data-field="input"]').value.trim() &&
        item.querySelector('[data-field="expected_output"]').value.trim(),
    ),
  };

  for (const [key, isReady] of Object.entries(ready)) {
    const item = document.querySelector(`[data-readiness="${key}"]`);
    item.classList.toggle("is-ready", Boolean(isReady));
    item.querySelector(".readiness-mark").textContent = isReady ? "✓" : "·";
  }
  const allReady = Object.values(ready).every(Boolean);
  publishButton.disabled = !allReady;
  return allReady;
}

function setEditState(data) {
  version = data.version;
  refreshTestFileNames();
  document.getElementById("formTitle").textContent = "Chỉnh sửa bài tập";
  document.getElementById("formSubtitle").textContent =
    data.status === "published"
      ? `Phiên bản ${data.version} đang công khai. Lưu thay đổi sẽ tạo phiên bản mới.`
      : data.status === "archived"
        ? `Bài đã lưu trữ · phiên bản ${data.version}`
        : `Bản nháp · phiên bản ${data.version}`;
  const badge = document.getElementById("draftBadge");
  badge.textContent =
    data.status === "published"
      ? "Đã xuất bản"
      : data.status === "archived"
        ? "Đã lưu trữ"
        : "Bản nháp";
  badge.hidden = false;
  saveButton.textContent =
    data.status === "published" ? "Lưu phiên bản mới" : "Lưu bản nháp";
  publishButton.hidden =
    data.status === "published" || data.status === "archived";
  archiveButton.hidden = data.status === "archived";
  renderPublishReadiness();
}

async function loadProblem(id) {
  const response = await apiFetch(`/api/v1/admin/problems/${id}`);
  if (!response.ok)
    throw new Error(
      response.status === 403
        ? "Bạn không có quyền quản lý bài này."
        : "Không tải được bài tập.",
    );
  const data = await response.json();
  await editorReady;
  setForm(data);
  setEditState(data);
}

function renderList(items) {
  const body = document.getElementById("authorProblemList");
  if (!items.length) {
    body.innerHTML =
      '<tr><td class="problem-empty" colspan="5">Chưa có bài tập. Tạo bản nháp đầu tiên.</td></tr>';
    return;
  }
  body.innerHTML = items
    .map(
      (item) => `<tr>
    <td>${escapeHtml(item.slug)}</td>
    <td>${escapeHtml(item.title)}</td>
    <td>${escapeHtml(item.difficulty)}</td>
    <td>${escapeHtml(item.status === "published" ? "Đã xuất bản" : item.status === "archived" ? "Đã lưu trữ" : "Bản nháp")}</td>
    <td>
      <a class="problem-name" href="/admin/problems/${item.id}/edit">Mở</a>
      <button class="btn btn-danger" type="button" data-delete-problem="${item.id}" data-problem-title="${escapeHtml(item.title)}">Xóa</button>
    </td>
  </tr>`,
    )
    .join("");
}

async function deleteProblem(id, title, button) {
  if (
    !confirm(
      `Xóa vĩnh viễn bài "${title}"? Bài đã có lượt nộp không thể xóa; hãy dùng Lưu trữ để giữ lịch sử.`,
    )
  ) {
    return;
  }

  button.disabled = true;
  listStatus.textContent = "Đang xóa bài tập…";
  try {
    const response = await apiFetch(`/api/v1/admin/problems/${id}`, {
      method: "DELETE",
    });
    if (!response.ok) {
      if (response.status === 409) {
        throw new Error(
          "Bài đã có lượt nộp nên không thể xóa. Hãy lưu trữ bài để giữ lịch sử.",
        );
      }
      if (response.status === 403) {
        throw new Error("Bạn không có quyền xóa bài tập này.");
      }
      if (response.status === 404) {
        throw new Error("Bài tập không còn tồn tại hoặc bạn không có quyền.");
      }
      throw new Error("Không xóa được bài tập.");
    }
    if (await loadList()) {
      listStatus.textContent = `Đã xóa bài "${title}".`;
    } else {
      button.closest("tr")?.remove();
    }
  } catch (error) {
    listStatus.textContent =
      error instanceof TypeError ? "Không kết nối được server." : error.message;
    button.disabled = false;
  }
}

async function loadList() {
  try {
    const response = await apiFetch("/api/v1/admin/problems");
    if (!response.ok)
      throw new Error(
        response.status === 403
          ? "Tài khoản cần role editor hoặc admin để quản lý bài."
          : "Không tải được danh sách bài.",
      );
    renderList(await response.json());
    listStatus.textContent = "";
    return true;
  } catch (error) {
    listStatus.textContent = error.message;
    return false;
  }
}

document
  .getElementById("authorProblemList")
  .addEventListener("click", (event) => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest("[data-delete-problem]");
    if (button) {
      deleteProblem(
        button.dataset.deleteProblem,
        button.dataset.problemTitle,
        button,
      );
    }
  });

async function saveDraft(event, { notify = true } = {}) {
  event?.preventDefault();
  if (!form.reportValidity()) return false;
  const payload = readForm();
  if (!payload.statement_md.trim()) {
    formStatus.textContent = "Hãy nhập nội dung đề bài trước khi lưu.";
    if (notify) {
      showSaveToast("Hãy nhập nội dung đề bài trước khi lưu.", "error", 8000);
    }
    return false;
  }
  saveButton.disabled = true;
  formStatus.textContent = "Đang lưu…";
  if (notify) showSaveToast("Đang lưu bài tập…", "pending");
  try {
    const response = await apiFetch(
      problemId
        ? `/api/v1/admin/problems/${problemId}`
        : "/api/v1/admin/problems",
      {
        method: problemId ? "PUT" : "POST",
        headers: problemId ? { "If-Match": `"${version}"` } : {},
        body: JSON.stringify(payload),
      },
    );
    if (!response.ok) {
      if (response.status === 409)
        throw new Error(
          "Mã bài đã được dùng hoặc bản này đã bị người khác cập nhật. Tải lại để lấy phiên bản mới.",
        );
      if (response.status === 400)
        throw new Error(
          "Dữ liệu chưa hợp lệ. Kiểm tra mã bài, giới hạn và nội dung các trường.",
        );
      if (response.status === 403)
        throw new Error("Bạn không có quyền quản lý bài tập.");
      throw new Error("Không lưu được bài tập.");
    }
    const result = await response.json();
    if (!problemId) {
      problemId = String(result.id);
      window.history.replaceState({}, "", `/admin/problems/${problemId}/edit`);
      updateCodeFileSelection();
    }
    version = result.version;
    setEditState({ ...result, status: result.status });
    const message =
      result.status === "published"
        ? `Đã lưu và cập nhật phiên bản ${version} đang công khai.`
        : "Đã lưu bản nháp.";
    formStatus.textContent = message;
    if (notify) showSaveToast(message, "success", 5000);
    return true;
  } catch (error) {
    const message =
      error instanceof TypeError ? "Không kết nối được server." : error.message;
    formStatus.textContent = message;
    if (notify) showSaveToast(message, "error", 8000);
    return false;
  } finally {
    saveButton.disabled = false;
  }
}

async function archiveProblem() {
  if (
    !problemId ||
    !confirm(
      "Lưu trữ bài này? Bài sẽ không còn xuất hiện trong danh sách công khai.",
    )
  )
    return;
  archiveButton.disabled = true;
  formStatus.textContent = "Đang lưu trữ…";
  try {
    const response = await apiFetch(
      `/api/v1/admin/problems/${problemId}/archive`,
      { method: "POST" },
    );
    if (!response.ok) throw new Error("Không lưu trữ được bài tập.");
    window.location.assign("/admin/problems");
  } catch (error) {
    formStatus.textContent =
      error instanceof TypeError ? "Không kết nối được server." : error.message;
    archiveButton.disabled = false;
  }
}

async function publishProblem() {
  if (!form.reportValidity()) return;
  if (!renderPublishReadiness()) {
    formStatus.textContent =
      "Chưa thể xuất bản. Hoàn thiện các mục còn thiếu trong danh sách điều kiện.";
    return;
  }
  if (!(await saveDraft(undefined, { notify: false }))) return;
  publishButton.disabled = true;
  formStatus.textContent = "Đang kiểm tra và xuất bản…";
  try {
    const response = await apiFetch(
      `/api/v1/admin/problems/${problemId}/publish`,
      { method: "POST" },
    );
    if (!response.ok) {
      if (response.status === 400)
        throw new Error(
          "Chưa đủ điều kiện xuất bản. Kiểm tra đề bài, ví dụ và test ẩn.",
        );
      throw new Error("Không xuất bản được bài tập.");
    }
    const result = await response.json();
    version = result.version;
    setEditState(result);
    formStatus.textContent = "Bài tập đã được xuất bản.";
  } catch (error) {
    formStatus.textContent =
      error instanceof TypeError ? "Không kết nối được server." : error.message;
  } finally {
    renderPublishReadiness();
  }
}

document
  .getElementById("addExample")
  .addEventListener("click", () => addExample());
document.getElementById("addTest").addEventListener("click", () => addTest());
const descriptionTabs = [
  ...document.querySelectorAll(".admin-tab-btn[data-tab]"),
];
for (const tab of descriptionTabs) {
  tab.addEventListener("click", () => {
    for (const candidate of descriptionTabs) {
      const selected = candidate === tab;
      candidate.classList.toggle("active", selected);
      candidate.setAttribute("aria-selected", String(selected));
      document.getElementById(candidate.getAttribute("aria-controls")).hidden =
        !selected;
    }
    if (tab.dataset.tab === "statement" && editor) {
      requestAnimationFrame(() => editor.layout());
    }
  });
}
judgeModeSelect.addEventListener("change", toggleLeetcodeWorkspace);
importTestFilesBtn.addEventListener("click", () => importTestFilesInput.click());
importTestFilesInput.addEventListener("change", async () => {
  await importTestFiles(importTestFilesInput.files);
  importTestFilesInput.value = "";
});
testDropzone.addEventListener("dragover", (event) => {
  event.preventDefault();
  testDropzone.classList.add("is-dragover");
});
testDropzone.addEventListener("dragleave", () => {
  testDropzone.classList.remove("is-dragover");
});
testDropzone.addEventListener("drop", async (event) => {
  event.preventDefault();
  testDropzone.classList.remove("is-dragover");
  await importTestFiles(event.dataTransfer?.files || []);
});
for (const button of codeFileButtons) {
  button.addEventListener("click", () =>
    selectCodeFile(button.dataset.codeFile),
  );
}
form.addEventListener("submit", saveDraft);
saveButton.addEventListener("click", saveDraft);
form.addEventListener("input", renderPublishReadiness);
form.addEventListener("change", renderPublishReadiness);
publishButton.addEventListener("click", publishProblem);
archiveButton.addEventListener("click", archiveProblem);

if (window.location.pathname === "/admin/problems") {
  listMain.hidden = false;
  formView.hidden = true;
  listView.hidden = false;
  loadList();
} else {
  listMain.hidden = true;
  listView.hidden = true;
  formView.hidden = false;
  form.hidden = true;
  formStatus.textContent = "Đang tải dữ liệu bài tập…";
  (async () => {
    try {
      const permission = await apiFetch("/api/v1/admin/problems");
      if (!permission.ok) {
        throw new Error(
          permission.status === 403
            ? "Tài khoản cần role editor hoặc admin để quản lý bài."
            : "Không thể xác minh quyền quản lý bài.",
        );
      }
      initializeMonaco();
      if (problemId) {
        await loadProblem(problemId);
      } else {
        await editorReady;
        setForm();
      }
      form.hidden = false;
      formStatus.textContent = "";
      requestAnimationFrame(() => {
        editor?.layout();
        codeEditor?.layout();
      });
      renderPublishReadiness();
    } catch (error) {
      formStatus.textContent =
        error instanceof TypeError
          ? "Không kết nối được server."
          : error.message;
    }
  })();
}
