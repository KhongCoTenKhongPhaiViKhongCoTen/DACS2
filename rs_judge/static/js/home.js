function clearSession() {
  sessionStorage.removeItem("algohub_access_token");
  sessionStorage.removeItem("algohub_refresh_token");
  sessionStorage.removeItem("algohub_user");
  sessionStorage.removeItem("algohub_expires_at");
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
    // Thử refresh trước khi logout
    const refreshed = await refreshAccessToken();
    if (!refreshed) {
      clearSession();
      window.location.replace("/login?expired=1");
      return;
    }
  }

  try {
    const user = JSON.parse(storedUser);
    document.getElementById("welcomeName").textContent = user.display_name || "bạn";
    document.getElementById("headerUser").textContent = user.display_name || user.email;
    document.getElementById("accountName").textContent = user.display_name || "—";
    document.getElementById("accountEmail").textContent = user.email || "—";
    const roleNames = { learner: "Học viên", editor: "Biên tập viên", admin: "Quản trị viên" };
    const role = roleNames[user.role] || user.role || "—";
    document.getElementById("accountRole").textContent = role;
    document.getElementById("userRole").textContent = role;
  } catch {
    clearSession();
    window.location.replace("/login");
  }
})();

document.getElementById("logoutButton").addEventListener("click", async () => {
  const refreshToken = sessionStorage.getItem("algohub_refresh_token");
  if (refreshToken) {
    try {
      await fetch("/api/v1/auth/logout", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ refresh_token: refreshToken }),
      });
    } catch {
      // Ignore logout errors
    }
  }
  clearSession();
  window.location.replace("/login");
});
