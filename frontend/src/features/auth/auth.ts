import { ApiError, checkHealth, loginUser, registerUser } from "./api";
import type { AuthUser, LoginResponse } from "./types";

type AuthMode = "login" | "register";

function element<T extends HTMLElement>(id: string): T {
  const result = document.getElementById(id);
  if (!result) {
    throw new Error(`Không tìm thấy phần tử giao diện #${id}`);
  }
  return result as T;
}

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.status === 400)
      return "Thông tin chưa hợp lệ. Hãy kiểm tra lại các ô đã nhập.";
    if (error.status === 401)
      return "Email hoặc mật khẩu không đúng, hoặc tài khoản đã bị khóa.";
    if (error.status === 409)
      return "Email này đã được đăng ký. Hãy đăng nhập hoặc dùng email khác.";
    if (error.status >= 500)
      return "Server gặp lỗi. Hãy kiểm tra server và database.";
    return `Yêu cầu thất bại (HTTP ${error.status}).`;
  }

  if (error instanceof TypeError) {
    return "Không kết nối được server. Hãy kiểm tra server Rust có đang chạy không.";
  }
  return "Đã có lỗi xảy ra. Hãy thử lại.";
}

function passwordByteLength(value: string): number {
  return new TextEncoder().encode(value).length;
}

export function initAuthPage(): void {
  const form = element<HTMLFormElement>("authForm");
  const nameField = element<HTMLDivElement>("nameField");
  const displayName = element<HTMLInputElement>("displayName");
  const email = element<HTMLInputElement>("email");
  const password = element<HTMLInputElement>("password");
  const message = element<HTMLDivElement>("message");
  const submitButton = element<HTMLButtonElement>("submitButton");
  const sessionPanel = element<HTMLElement>("sessionPanel");
  const loginTab = element<HTMLButtonElement>("loginTab");
  const registerTab = element<HTMLButtonElement>("registerTab");
  let mode: AuthMode = "login";
  let accessToken = sessionStorage.getItem("algohub_access_token") ?? "";

  const setMessage = (text: string, kind: "success" | "error"): void => {
    message.textContent = text;
    message.className = `message show ${kind}`;
  };

  const clearMessage = (): void => {
    message.textContent = "";
    message.className = "message";
  };

  const setMode = (nextMode: AuthMode): void => {
    mode = nextMode;
    const registering = mode === "register";
    nameField.hidden = !registering;
    displayName.required = registering;
    element<HTMLElement>("passwordHint").hidden = !registering;
    password.autocomplete = registering ? "new-password" : "current-password";
    element<HTMLElement>("formTitle").textContent = registering
      ? "Tạo tài khoản mới"
      : "Chào mừng trở lại";
    element<HTMLElement>("formSubtitle").textContent = registering
      ? "Điền thông tin để bắt đầu luyện tập."
      : "Đăng nhập để tiếp tục sử dụng AlgoHub.";
    submitButton.textContent = registering ? "Tạo tài khoản" : "Đăng nhập";
    loginTab.setAttribute("aria-selected", String(!registering));
    registerTab.setAttribute("aria-selected", String(registering));
    sessionPanel.classList.remove("show");
    clearMessage();
  };

  const showSession = (user: AuthUser, token: string): void => {
    accessToken = token;
    sessionStorage.setItem("algohub_access_token", token);
    element<HTMLElement>("userInfo").textContent =
      `${user.display_name} · ${user.email} · ID ${user.id}`;
    element<HTMLElement>("userRole").textContent = user.role;
    element<HTMLElement>("tokenText").textContent = token;
    sessionPanel.classList.add("show");
  };

  form.addEventListener("submit", async (event: SubmitEvent) => {
    event.preventDefault();
    clearMessage();
    sessionPanel.classList.remove("show");

    const submittedMode = mode;
    const emailValue = email.value.trim();
    const passwordValue = password.value;
    const displayNameValue = displayName.value.trim();

    if (!email.checkValidity()) {
      setMessage("Hãy nhập địa chỉ email hợp lệ.", "error");
      email.focus();
      return;
    }
    if (
      submittedMode === "register" &&
      (Array.from(passwordValue).length < 8 ||
        passwordByteLength(passwordValue) > 128)
    ) {
      setMessage("Mật khẩu cần từ 8 đến 128 byte.", "error");
      password.focus();
      return;
    }
    if (submittedMode === "register" && !displayNameValue) {
      setMessage("Hãy nhập tên hiển thị.", "error");
      displayName.focus();
      return;
    }

    submitButton.disabled = true;
    submitButton.textContent =
      submittedMode === "register" ? "Đang tạo tài khoản…" : "Đang đăng nhập…";

    try {
      if (submittedMode === "register") {
        const result = await registerUser({
          email: emailValue,
          password: passwordValue,
          display_name: displayNameValue,
        });
        email.value = result.email;
        password.value = "";
        setMode("login");
        setMessage(
          "Tạo tài khoản thành công. Bạn có thể đăng nhập ngay.",
          "success",
        );
        password.focus();
      } else {
        const result: LoginResponse = await loginUser({
          email: emailValue,
          password: passwordValue,
        });
        showSession(result.user, result.access_token);
        setMessage(
          "Đăng nhập thành công. Server đã cấp access token.",
          "success",
        );
      }
    } catch (error: unknown) {
      setMessage(errorMessage(error), "error");
    } finally {
      submitButton.disabled = false;
      submitButton.textContent =
        mode === "register" ? "Tạo tài khoản" : "Đăng nhập";
    }
  });

  loginTab.addEventListener("click", () => setMode("login"));
  registerTab.addEventListener("click", () => setMode("register"));

  element<HTMLButtonElement>("togglePassword").addEventListener(
    "click",
    (event: MouseEvent) => {
      const button = event.currentTarget as HTMLButtonElement;
      const visible = password.type === "password";
      password.type = visible ? "text" : "password";
      button.textContent = visible ? "Ẩn" : "Hiện";
    },
  );

  element<HTMLButtonElement>("copyToken").addEventListener(
    "click",
    async () => {
      try {
        await navigator.clipboard.writeText(accessToken);
        const button = element<HTMLButtonElement>("copyToken");
        button.textContent = "Đã sao chép";
        window.setTimeout(() => {
          button.textContent = "Sao chép";
        }, 1600);
      } catch {
        setMessage(
          "Không thể sao chép tự động. Hãy chọn token để sao chép.",
          "error",
        );
      }
    },
  );

  element<HTMLButtonElement>("logoutButton").addEventListener("click", () => {
    sessionStorage.removeItem("algohub_access_token");
    accessToken = "";
    sessionPanel.classList.remove("show");
    setMessage("Đã xóa token khỏi tab hiện tại.", "success");
  });

  void checkHealth()
    .then((health) => {
      const connected =
        health.status === "ok" && health.database === "connected";
      element<HTMLSpanElement>("apiDot").classList.add(
        connected ? "online" : "offline",
      );
      element<HTMLSpanElement>("apiText").textContent = connected
        ? "API và database đang hoạt động"
        : "API hoạt động, cần kiểm tra database";
    })
    .catch(() => {
      element<HTMLSpanElement>("apiDot").classList.add("offline");
      element<HTMLSpanElement>("apiText").textContent =
        "Không kết nối được API";
    });

  if (accessToken) {
    element<HTMLElement>("tokenText").textContent = accessToken;
    element<HTMLElement>("userInfo").textContent =
      "Token còn trong tab; đăng nhập lại để tải thông tin tài khoản.";
    element<HTMLElement>("userRole").textContent = "đã lưu";
    sessionPanel.classList.add("show");
  }
}
