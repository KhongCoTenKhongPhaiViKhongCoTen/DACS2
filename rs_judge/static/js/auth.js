const byId = (id) => document.getElementById(id);

const form = byId("authForm");
const nameField = byId("nameField");
const displayName = byId("displayName");
const email = byId("email");
const password = byId("password");
const message = byId("message");
const submitButton = byId("submitButton");
const sessionPanel = byId("sessionPanel");
const loginTab = byId("loginTab");
const registerTab = byId("registerTab");

let mode = "login";
let accessToken = sessionStorage.getItem("algohub_access_token") || "";

function setMessage(text, type) {
  message.textContent = text;
  message.className = `message show ${type}`;
}

function clearMessage() {
  message.textContent = "";
  message.className = "message";
}

function setMode(nextMode) {
  mode = nextMode;
  const registering = mode === "register";

  nameField.hidden = !registering;
  displayName.required = registering;
  byId("passwordHint").hidden = !registering;
  password.autocomplete = registering ? "new-password" : "current-password";
  byId("formTitle").textContent = registering ? "Tạo tài khoản mới" : "Chào mừng trở lại";
  byId("formSubtitle").textContent = registering
    ? "Điền thông tin để bắt đầu luyện tập."
    : "Đăng nhập để tiếp tục sử dụng AlgoHub.";
  submitButton.textContent = registering ? "Tạo tài khoản" : "Đăng nhập";
  loginTab.setAttribute("aria-selected", String(!registering));
  registerTab.setAttribute("aria-selected", String(registering));
  sessionPanel.classList.remove("show");
  clearMessage();
}

function showSession(user, token) {
  accessToken = token;
  sessionStorage.setItem("algohub_access_token", token);
  byId("userInfo").textContent = `${user.display_name} · ${user.email} · ID ${user.id}`;
  byId("userRole").textContent = user.role;
  byId("tokenText").textContent = token;
  sessionPanel.classList.add("show");
}

function errorMessage(status) {
  if (status === 400) return "Thông tin chưa hợp lệ. Hãy kiểm tra lại các ô đã nhập.";
  if (status === 401) return "Email hoặc mật khẩu không đúng, hoặc tài khoản đã bị khóa.";
  if (status === 409) return "Email này đã được đăng ký. Hãy đăng nhập hoặc dùng email khác.";
  if (status >= 500) return "Server gặp lỗi. Hãy kiểm tra server và database.";
  return `Yêu cầu thất bại (HTTP ${status}).`;
}

async function sendJson(url, body) {
  const response = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

  if (!response.ok) {
    throw new Error(errorMessage(response.status));
  }
  return response.json();
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  clearMessage();
  sessionPanel.classList.remove("show");

  const submittedMode = mode;
  const inputEmail = email.value.trim();
  const inputPassword = password.value;
  const inputName = displayName.value.trim();

  if (!email.checkValidity()) {
    setMessage("Hãy nhập địa chỉ email hợp lệ.", "error");
    email.focus();
    return;
  }
  if (
    submittedMode === "register" &&
    ([...inputPassword].length < 8 || new TextEncoder().encode(inputPassword).length > 128)
  ) {
    setMessage("Mật khẩu cần ít nhất 8 ký tự; tối đa 128 byte.", "error");
    password.focus();
    return;
  }
  if (submittedMode === "register" && !inputName) {
    setMessage("Hãy nhập tên hiển thị.", "error");
    displayName.focus();
    return;
  }

  submitButton.disabled = true;
  submitButton.textContent = submittedMode === "register" ? "Đang tạo tài khoản…" : "Đang đăng nhập…";

  try {
    if (submittedMode === "register") {
      const result = await sendJson("/api/v1/auth/register", {
        email: inputEmail,
        password: inputPassword,
        display_name: inputName,
      });
      email.value = result.email;
      password.value = "";
      setMode("login");
      setMessage("Tạo tài khoản thành công. Bạn có thể đăng nhập ngay.", "success");
      password.focus();
    } else {
      const result = await sendJson("/api/v1/auth/login", {
        email: inputEmail,
        password: inputPassword,
      });
      showSession(result.user, result.access_token);
      setMessage("Đăng nhập thành công. Server đã cấp access token.", "success");
    }
  } catch (error) {
    const text = error instanceof TypeError
      ? "Không kết nối được server. Hãy kiểm tra server Rust có đang chạy không."
      : error.message;
    setMessage(text, "error");
  } finally {
    submitButton.disabled = false;
    submitButton.textContent = mode === "register" ? "Tạo tài khoản" : "Đăng nhập";
  }
});

loginTab.addEventListener("click", () => setMode("login"));
registerTab.addEventListener("click", () => setMode("register"));

byId("togglePassword").addEventListener("click", (event) => {
  const visible = password.type === "password";
  password.type = visible ? "text" : "password";
  event.currentTarget.textContent = visible ? "Ẩn" : "Hiện";
});

byId("copyToken").addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText(accessToken);
    byId("copyToken").textContent = "Đã sao chép";
    window.setTimeout(() => { byId("copyToken").textContent = "Sao chép"; }, 1600);
  } catch {
    setMessage("Không thể sao chép tự động. Hãy chọn token để sao chép.", "error");
  }
});

byId("logoutButton").addEventListener("click", () => {
  sessionStorage.removeItem("algohub_access_token");
  accessToken = "";
  sessionPanel.classList.remove("show");
  setMessage("Đã xóa token khỏi tab hiện tại.", "success");
});

fetch("/health")
  .then((response) => {
    if (!response.ok) throw new Error("API unavailable");
    return response.json();
  })
  .then((health) => {
    const connected = health.status === "ok" && health.database === "connected";
    byId("apiDot").classList.add(connected ? "online" : "offline");
    byId("apiText").textContent = connected
      ? "API và database đang hoạt động"
      : "API hoạt động, cần kiểm tra database";
  })
  .catch(() => {
    byId("apiDot").classList.add("offline");
    byId("apiText").textContent = "Không kết nối được API";
  });

if (accessToken) {
  byId("tokenText").textContent = accessToken;
  byId("userInfo").textContent = "Token còn trong tab; đăng nhập lại để tải thông tin tài khoản.";
  byId("userRole").textContent = "đã lưu";
  sessionPanel.classList.add("show");
}
