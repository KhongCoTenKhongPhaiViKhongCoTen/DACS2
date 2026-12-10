const profileForm = document.getElementById("profileForm");
const passwordForm = document.getElementById("passwordForm");
const errorBox = document.getElementById("error");
const logoutAllBtn = document.getElementById("logoutAllBtn");

const profileSaveBtn = document.getElementById("profileSaveBtn");
const passwordSaveBtn = document.getElementById("passwordSaveBtn");

function showError(text) {
  errorBox.textContent = text;
  errorBox.hidden = false;
}

function hideError() {
  errorBox.hidden = true;
  errorBox.textContent = "";
}

function getError(status) {
  if (status === 401) return "Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại.";
  if (status === 400) return "Thông tin chưa hợp lệ. Hãy kiểm tra lại.";
  if (status === 409) return "Thông tin bị trùng lặp.";
  if (status >= 500) return "Server gặp lỗi. Hãy thử lại sau.";
  return `Yêu cầu thất bại (HTTP ${status}).`;
}

async function refreshAccessToken() {
  const refreshToken = sessionStorage.getItem("algohub_refresh_token");
  if (!refreshToken) return false;

  try {
    const response = await fetch("/api/v1/auth/refresh", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ refresh_token: refreshToken }),
    });
    if (!response.ok) return false;
    const result = await response.json();
    sessionStorage.setItem("algohub_access_token", result.access_token);
    sessionStorage.setItem("algohub_refresh_token", result.refresh_token);
    sessionStorage.setItem("algohub_expires_at", String(Date.now() + result.expires_in * 1000));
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

// Toggle password visibility
for (const toggle of document.querySelectorAll(".toggle-password")) {
  toggle.addEventListener("click", (event) => {
    const button = event.currentTarget;
    const input = button.parentElement.querySelector("input");
    const visible = input.type === "password";
    input.type = visible ? "text" : "password";
    button.textContent = visible ? "Ẩn" : "Hiện";
    button.setAttribute("aria-label", visible ? "Ẩn mật khẩu" : "Hiện mật khẩu");
  });
}

// Load user info on page load
async function loadUserInfo() {
  hideError();
  try {
    const response = await apiFetch("/api/v1/auth/me");
    if (!response.ok) {
      if (response.status === 401) {
        window.location.replace("/login?expired=1");
        return;
      }
      throw new Error(getError(response.status));
    }
    const user = await response.json();

    document.getElementById("displayName").value = user.display_name || "";
    document.getElementById("email").value = user.email || "";
    const roleNames = { learner: "Học viên", editor: "Biên tập viên", admin: "Quản trị viên" };
    document.getElementById("role").value = roleNames[user.role] || user.role || "—";

    // TODO: created_at cần endpoint /me trả về thêm trường này
    document.getElementById("memberSince").value = "Đang tải...";
    try {
      const meResponse = await apiFetch("/api/v1/auth/me");
      if (meResponse.ok) {
        const meData = await meResponse.json();
        // Nếu backend trả created_at thì dùng, tạm thời để placeholder
        document.getElementById("memberSince").value = "—";
      }
    } catch {
      document.getElementById("memberSince").value = "—";
    }

    // Update header user name
    const storedUser = sessionStorage.getItem("algohub_user");
    if (storedUser) {
      try {
        const u = JSON.parse(storedUser);
        u.display_name = user.display_name;
        sessionStorage.setItem("algohub_user", JSON.stringify(u));
      } catch { }
    }
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server." : error.message);
  }
}

// Profile form submit
profileForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  hideError();

  const displayName = document.getElementById("displayName").value.trim();
  if (!displayName) return showError("Hãy nhập tên hiển thị.");
  if (displayName.length > 80) return showError("Tên hiển thị tối đa 80 ký tự.");

  profileSaveBtn.disabled = true;
  profileSaveBtn.textContent = "Đang lưu…";

  try {
    const response = await apiFetch("/api/v1/auth/me", {
      method: "PATCH",
      body: JSON.stringify({ display_name: displayName }),
    });
    if (!response.ok) throw new Error(getError(response.status));

    // Update sessionStorage
    const storedUser = sessionStorage.getItem("algohub_user");
    if (storedUser) {
      try {
        const u = JSON.parse(storedUser);
        u.display_name = displayName;
        sessionStorage.setItem("algohub_user", JSON.stringify(u));
      } catch { }
    }

    // Update header
    document.getElementById("headerUser").textContent = displayName;
    document.getElementById("welcomeName").textContent = displayName;
    document.getElementById("accountName").textContent = displayName;

    showError("Đã cập nhật tên hiển thị.");
    errorBox.style.background = "#e6f4ea";
    errorBox.style.color = "#137333";
    setTimeout(() => {
      errorBox.style.background = "";
      errorBox.style.color = "";
      hideError();
    }, 3000);
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server." : error.message);
  } finally {
    profileSaveBtn.disabled = false;
    profileSaveBtn.textContent = "Lưu thay đổi";
  }
});

// Password form submit
passwordForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  hideError();

  const currentPassword = document.getElementById("currentPassword").value;
  const newPassword = document.getElementById("newPassword").value;
  const confirmPassword = document.getElementById("confirmPassword").value;

  if (!currentPassword) return showError("Hãy nhập mật khẩu hiện tại.");
  if (!newPassword) return showError("Hãy nhập mật khẩu mới.");
  if (newPassword.length < 12) return showError("Mật khẩu mới cần ít nhất 12 ký tự.");
  if (new TextEncoder().encode(newPassword).length > 128) return showError("Mật khẩu mới tối đa 128 byte.");
  if (newPassword !== confirmPassword) return showError("Hai mật khẩu mới chưa trùng khớp.");
  if (currentPassword === newPassword) return showError("Mật khẩu mới phải khác mật khẩu hiện tại.");

  passwordSaveBtn.disabled = true;
  passwordSaveBtn.textContent = "Đang đổi…";

  try {
    const response = await apiFetch("/api/v1/auth/password", {
      method: "PATCH",
      body: JSON.stringify({ current_password: currentPassword, new_password: newPassword }),
    });
    if (!response.ok) throw new Error(getError(response.status));

    // Clear password fields
    document.getElementById("currentPassword").value = "";
    document.getElementById("newPassword").value = "";
    document.getElementById("confirmPassword").value = "";

    showError("Đã đổi mật khẩu thành công.");
    errorBox.style.background = "#e6f4ea";
    errorBox.style.color = "#137333";
    setTimeout(() => {
      errorBox.style.background = "";
      errorBox.style.color = "";
      hideError();
    }, 3000);
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server." : error.message);
  } finally {
    passwordSaveBtn.disabled = false;
    passwordSaveBtn.textContent = "Đổi mật khẩu";
  }
});

// Logout all devices
logoutAllBtn.addEventListener("click", async () => {
  if (!confirm("Đăng xuất khỏi tất cả thiết bị? Bạn sẽ cần đăng nhập lại.")) return;

  hideError();
  logoutAllBtn.disabled = true;
  logoutAllBtn.textContent = "Đang xử lý…";

  try {
    const response = await apiFetch("/api/v1/auth/logout-all", {
      method: "POST",
    });
    if (!response.ok) throw new Error(getError(response.status));

    // Clear session and redirect
    sessionStorage.removeItem("algohub_access_token");
    sessionStorage.removeItem("algohub_refresh_token");
    sessionStorage.removeItem("algohub_user");
    sessionStorage.removeItem("algohub_expires_at");
    window.location.replace("/login");
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server." : error.message);
    logoutAllBtn.disabled = false;
    logoutAllBtn.textContent = "Đăng xuất khỏi tất cả thiết bị";
  }
});

// Check auth on load
(async function init() {
  const token = sessionStorage.getItem("algohub_access_token");
  const storedUser = sessionStorage.getItem("algohub_user");
  const expiresAt = Number(sessionStorage.getItem("algohub_expires_at"));

  if (!token || !storedUser) {
    window.location.replace("/login");
    return;
  }

  if (expiresAt && Date.now() >= expiresAt) {
    const refreshed = await refreshAccessToken();
    if (!refreshed) {
      sessionStorage.removeItem("algohub_access_token");
      sessionStorage.removeItem("algohub_refresh_token");
      sessionStorage.removeItem("algohub_user");
      sessionStorage.removeItem("algohub_expires_at");
      window.location.replace("/login?expired=1");
      return;
    }
  }

  loadUserInfo();
})();