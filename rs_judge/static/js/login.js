const form = document.getElementById("loginForm");
const email = document.getElementById("email");
const password = document.getElementById("password");
const errorBox = document.getElementById("error");
const notice = document.getElementById("notice");
const loginButton = document.getElementById("loginButton");

function showError(text) {
  errorBox.textContent = text;
  errorBox.hidden = false;
}

function getError(status) {
  if (status === 401) return "Email hoặc mật khẩu không đúng, hoặc tài khoản đã bị khóa.";
  if (status === 400) return "Email hoặc mật khẩu chưa hợp lệ.";
  if (status >= 500) return "Server gặp lỗi. Hãy kiểm tra database rồi thử lại.";
  return `Đăng nhập chưa thành công (HTTP ${status}).`;
}

const query = new URLSearchParams(window.location.search);
if (query.get("registered") === "1") {
  notice.textContent = "Tạo tài khoản thành công. Bạn có thể đăng nhập ngay.";
  notice.hidden = false;
}
if (query.get("expired") === "1") {
  notice.textContent = "Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại.";
  notice.hidden = false;
}

document.getElementById("togglePassword").addEventListener("click", (event) => {
  const button = event.currentTarget;
  const visible = password.type === "password";
  password.type = visible ? "text" : "password";
  button.textContent = visible ? "Ẩn" : "Hiện";
  button.setAttribute("aria-label", visible ? "Ẩn mật khẩu" : "Hiện mật khẩu");
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  errorBox.hidden = true;
  if (!email.checkValidity()) return showError("Hãy nhập địa chỉ email hợp lệ.");
  if (!password.value) return showError("Hãy nhập mật khẩu.");

  loginButton.disabled = true;
  loginButton.innerHTML = "<span>Đang đăng nhập…</span><span aria-hidden=\"true\">···</span>";
  try {
    const response = await fetch("/api/v1/auth/login", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email: email.value.trim(), password: password.value }),
    });
    if (!response.ok) throw new Error(getError(response.status));
    const result = await response.json();
    // Lưu access token, refresh token, user info
    sessionStorage.setItem("algohub_access_token", result.access_token);
    sessionStorage.setItem("algohub_refresh_token", result.refresh_token);
    sessionStorage.setItem("algohub_user", JSON.stringify(result.user));
    sessionStorage.setItem("algohub_expires_at", String(Date.now() + result.expires_in * 1000));
    window.location.replace("/");
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server. Hãy kiểm tra server có đang chạy không." : error.message);
  } finally {
    loginButton.disabled = false;
    loginButton.innerHTML = "<span>Đăng nhập</span><span aria-hidden=\"true\">→</span>";
  }
});

fetch("/health").then((response) => {
  if (!response.ok) throw new Error("API unavailable");
  return response.json();
}).then((health) => {
  const online = health.status === "ok" && health.database === "connected";
  document.getElementById("serverDot").classList.add(online ? "online" : "offline");
  document.getElementById("serverStatus").textContent = online ? "Server và database đang hoạt động" : "Cần kiểm tra kết nối database";
}).catch(() => {
  document.getElementById("serverDot").classList.add("offline");
  document.getElementById("serverStatus").textContent = "Không kết nối được server";
});
