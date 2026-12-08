function clearSession() {
  sessionStorage.removeItem("algohub_access_token");
  sessionStorage.removeItem("algohub_user");
  sessionStorage.removeItem("algohub_expires_at");
}

const token = sessionStorage.getItem("algohub_access_token");
const storedUser = sessionStorage.getItem("algohub_user");
const expiresAt = Number(sessionStorage.getItem("algohub_expires_at"));

if (!token || !storedUser) {
  window.location.replace("/login");
} else if (expiresAt && Date.now() >= expiresAt) {
  clearSession();
  window.location.replace("/login?expired=1");
} else {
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
}

document.getElementById("logoutButton").addEventListener("click", () => {
  clearSession();
  window.location.replace("/login");
});
