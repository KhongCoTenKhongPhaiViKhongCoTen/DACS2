const statusMessage = document.getElementById("userAdminStatus");
const userList = document.getElementById("userAdminList");
const searchForm = document.getElementById("searchForm");
const searchInput = document.getElementById("searchInput");
const clearSearchButton = document.getElementById("clearSearch");
const previousPageButton = document.getElementById("previousPage");
const nextPageButton = document.getElementById("nextPage");
const pageLabel = document.getElementById("pageLabel");

const pageSize = 25;
let currentPage = 1;
let totalUsers = 0;
let currentUserId = 0;

const roleLabels = {
  learner: "Học viên",
  editor: "Biên tập viên",
  admin: "Quản trị viên",
};
const statusLabels = {
  active: "Hoạt động",
  disabled: "Đã khóa",
};

function showStatus(message, isError = false) {
  statusMessage.textContent = message;
  statusMessage.classList.toggle("user-admin-status-error", isError);
}

function clearSession() {
  sessionStorage.removeItem("algohub_access_token");
  sessionStorage.removeItem("algohub_user");
  sessionStorage.removeItem("algohub_expires_at");
}

async function refreshAccessToken() {
  try {
    const response = await fetch("/api/v1/auth/refresh", { method: "POST" });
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
    if (!(await refreshAccessToken())) {
      clearSession();
      window.location.replace("/login");
      throw new Error("Phiên đăng nhập đã hết hạn.");
    }
    token = sessionStorage.getItem("algohub_access_token");
  }

  const headers = {
    "Content-Type": "application/json",
    Authorization: `Bearer ${token}`,
    ...options.headers,
  };
  let response = await fetch(url, { ...options, headers });
  if (response.status === 401 && (await refreshAccessToken())) {
    token = sessionStorage.getItem("algohub_access_token");
    headers.Authorization = `Bearer ${token}`;
    response = await fetch(url, { ...options, headers });
  }
  if (response.status === 401) {
    clearSession();
    window.location.replace("/login?expired=1");
  }
  return response;
}

function errorText(status) {
  if (status === 400) return "Dữ liệu không hợp lệ.";
  if (status === 401) return "Phiên đăng nhập không hợp lệ. Hãy đăng nhập lại.";
  if (status === 403) return "Chỉ quản trị viên mới được quản lý tài khoản.";
  if (status === 404) return "Không tìm thấy tài khoản.";
  if (status === 409) {
    return "Không thể thay đổi tài khoản gốc, tự thay đổi tài khoản hoặc vô hiệu hóa quản trị viên cuối cùng.";
  }
  if (status >= 500) return "Server gặp lỗi. Hãy thử lại sau.";
  return `Yêu cầu thất bại (HTTP ${status}).`;
}

function makeCell(value) {
  const cell = document.createElement("td");
  cell.textContent = value;
  return cell;
}

function makeSelect(values, labels, selected) {
  const select = document.createElement("select");
  for (const value of values) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = labels[value];
    option.selected = value === selected;
    select.append(option);
  }
  return select;
}

function makeUserRow(user) {
  const row = document.createElement("tr");
  row.append(
    makeCell(String(user.id)),
    makeCell(user.display_name),
    makeCell(user.email),
  );

  const roleCell = document.createElement("td");
  const roleSelect = makeSelect(
    ["learner", "editor", "admin"],
    roleLabels,
    user.role,
  );
  roleCell.append(roleSelect);
  row.append(roleCell);

  const statusCell = document.createElement("td");
  const statusSelect = makeSelect(["active", "disabled"], statusLabels, user.status);
  statusCell.append(statusSelect);
  row.append(statusCell, makeCell(user.created_at));

  const actionCell = document.createElement("td");
  const isSelf = Number(user.id) === currentUserId;
  if (user.is_root || isSelf) {
    const note = document.createElement("span");
    note.className = user.is_root ? "is-root" : "is-self";
    note.textContent = user.is_root
      ? isSelf
        ? "Tài khoản gốc · Của bạn"
        : "Tài khoản gốc"
      : "Tài khoản của bạn";
    actionCell.append(note);
    roleSelect.disabled = true;
    statusSelect.disabled = true;
  } else {
    const saveButton = document.createElement("button");
    saveButton.className = "btn btn-secondary";
    saveButton.type = "button";
    saveButton.textContent = "Lưu";
    saveButton.addEventListener("click", () =>
      updateUser(user.id, roleSelect.value, statusSelect.value, saveButton),
    );
    actionCell.append(saveButton);
  }
  row.append(actionCell);
  return row;
}

async function loadUsers() {
  showStatus("Đang tải tài khoản…");
  userList.replaceChildren();
  const params = new URLSearchParams({
    page: String(currentPage),
    per_page: String(pageSize),
  });
  const search = searchInput.value.trim();
  if (search) params.set("q", search);

  try {
    const response = await apiFetch(`/api/v1/admin/users?${params}`);
    if (!response.ok) throw new Error(errorText(response.status));
    const result = await response.json();
    totalUsers = result.total;

    if (result.users.length === 0) {
      const emptyRow = document.createElement("tr");
      const emptyCell = makeCell("Không tìm thấy tài khoản.");
      emptyCell.colSpan = 7;
      emptyRow.append(emptyCell);
      userList.append(emptyRow);
    } else {
      userList.append(...result.users.map(makeUserRow));
    }

    const pageCount = Math.max(1, Math.ceil(totalUsers / pageSize));
    pageLabel.textContent = `Trang ${currentPage} / ${pageCount} · ${totalUsers} tài khoản`;
    previousPageButton.disabled = currentPage <= 1;
    nextPageButton.disabled = currentPage >= pageCount;
    showStatus(`Đang hiển thị ${result.users.length} tài khoản.`);
    return true;
  } catch (error) {
    showStatus(
      error instanceof TypeError ? "Không kết nối được server." : error.message,
      true,
    );
    pageLabel.textContent = "";
    previousPageButton.disabled = true;
    nextPageButton.disabled = true;
    return false;
  }
}

async function updateUser(userId, role, status, button) {
  if (!confirm("Lưu thay đổi vai trò và trạng thái tài khoản này?")) return;
  button.disabled = true;
  showStatus("Đang lưu thay đổi…");

  try {
    const response = await apiFetch(`/api/v1/admin/users/${userId}`, {
      method: "PATCH",
      body: JSON.stringify({ role, status }),
    });
    if (!response.ok) throw new Error(errorText(response.status));
    if (await loadUsers()) showStatus("Đã cập nhật tài khoản.");
  } catch (error) {
    showStatus(
      error instanceof TypeError ? "Không kết nối được server." : error.message,
      true,
    );
    button.disabled = false;
  }
}

searchForm.addEventListener("submit", (event) => {
  event.preventDefault();
  currentPage = 1;
  loadUsers();
});

clearSearchButton.addEventListener("click", () => {
  searchInput.value = "";
  currentPage = 1;
  loadUsers();
});

previousPageButton.addEventListener("click", () => {
  if (currentPage > 1) {
    currentPage -= 1;
    loadUsers();
  }
});

nextPageButton.addEventListener("click", () => {
  if (currentPage * pageSize < totalUsers) {
    currentPage += 1;
    loadUsers();
  }
});

async function initialize() {
  try {
    const response = await apiFetch("/api/v1/auth/me");
    if (!response.ok) throw new Error(errorText(response.status));
    const user = await response.json();
    if (user.role !== "admin") {
      showStatus("Chỉ quản trị viên mới được quản lý tài khoản.", true);
      userList.replaceChildren();
      return;
    }
    currentUserId = Number(user.id);
    await loadUsers();
  } catch (error) {
    showStatus(
      error instanceof TypeError ? "Không kết nối được server." : error.message,
      true,
    );
  }
}

initialize();
