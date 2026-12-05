const form = document.querySelector("#authForm");
    const nameField = document.querySelector("#nameField");
    const displayName = document.querySelector("#displayName");
    const email = document.querySelector("#email");
    const password = document.querySelector("#password");
    const message = document.querySelector("#message");
    const submitButton = document.querySelector("#submitButton");
    const sessionPanel = document.querySelector("#sessionPanel");
    const loginTab = document.querySelector("#loginTab");
    const registerTab = document.querySelector("#registerTab");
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
      document.querySelector("#passwordHint").hidden = !registering;
      password.autocomplete = registering ? "new-password" : "current-password";
      document.querySelector("#formTitle").textContent = registering ? "Tạo tài khoản mới" : "Chào mừng trở lại";
      document.querySelector("#formSubtitle").textContent = registering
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
      document.querySelector("#userInfo").textContent = `${user.display_name} · ${user.email} · ID ${user.id}`;
      document.querySelector("#userRole").textContent = user.role;
      document.querySelector("#tokenText").textContent = token;
      sessionPanel.classList.add("show");
    }

    function messageFor(status) {
      if (status === 400) return "Dữ liệu chưa hợp lệ. Kiểm tra email, tên hiển thị và độ dài mật khẩu.";
      if (status === 401) return "Email hoặc mật khẩu không đúng, hoặc tài khoản đang bị vô hiệu hóa.";
      if (status === 409) return "Email này đã được đăng ký. Hãy đăng nhập hoặc dùng email khác.";
      if (status >= 500) return "Server gặp lỗi khi xử lý. Kiểm tra server và kết nối database.";
      return `Yêu cầu thất bại (HTTP ${status}).`;
    }

    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      clearMessage();
      sessionPanel.classList.remove("show");

      const payload = { email: email.value.trim(), password: password.value };
      if (mode === "register") payload.display_name = displayName.value.trim();
      if (!email.checkValidity()) {
        setMessage("Hãy nhập địa chỉ email hợp lệ.", "error");
        email.focus();
        return;
      }
      if (mode === "register" && (payload.password.length < 8 || payload.password.length > 128)) {
        setMessage("Mật khẩu cần từ 8 đến 128 ký tự.", "error");
        password.focus();
        return;
      }
      if (mode === "register" && !payload.display_name) {
        setMessage("Hãy nhập tên hiển thị.", "error");
        displayName.focus();
        return;
      }

      submitButton.disabled = true;
      submitButton.textContent = mode === "register" ? "Đang tạo tài khoản…" : "Đang đăng nhập…";
      try {
        const endpoint = mode === "register" ? "/api/v1/auth/register" : "/api/v1/auth/login";
        const response = await fetch(endpoint, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload),
        });
        const result = response.ok ? await response.json() : null;
        if (!response.ok) throw new Error(messageFor(response.status));

        if (mode === "register") {
          email.value = result.email;
          password.value = "";
          setMode("login");
          setMessage("Tạo tài khoản thành công. Bạn có thể đăng nhập ngay.", "success");
          password.focus();
        } else {
          showSession(result.user, result.access_token);
          setMessage("Đăng nhập thành công. Server đã cấp access token.", "success");
        }
      } catch (error) {
        const text = error instanceof TypeError
          ? "Không kết nối được server. Hãy kiểm tra server có đang chạy không."
          : error.message;
        setMessage(text, "error");
      } finally {
        submitButton.disabled = false;
        submitButton.textContent = mode === "register" ? "Tạo tài khoản" : "Đăng nhập";
      }
    });

    loginTab.addEventListener("click", () => setMode("login"));
    registerTab.addEventListener("click", () => setMode("register"));
    document.querySelector("#togglePassword").addEventListener("click", (event) => {
      const visible = password.type === "password";
      password.type = visible ? "text" : "password";
      event.currentTarget.textContent = visible ? "Ẩn" : "Hiện";
    });
    document.querySelector("#copyToken").addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(accessToken);
        document.querySelector("#copyToken").textContent = "Đã sao chép";
        setTimeout(() => { document.querySelector("#copyToken").textContent = "Sao chép"; }, 1600);
      } catch {
        setMessage("Trình duyệt không cho phép sao chép tự động. Bạn có thể chọn chuỗi token để sao chép.", "error");
      }
    });
    document.querySelector("#logoutButton").addEventListener("click", () => {
      sessionStorage.removeItem("algohub_access_token");
      accessToken = "";
      sessionPanel.classList.remove("show");
      setMessage("Đã xóa token khỏi phiên tab hiện tại.", "success");
    });

    fetch("/health").then((response) => {
      if (!response.ok) throw new Error("API offline");
      return response.json();
    }).then((health) => {
      const connected = health.status === "ok" && health.database === "connected";
      document.querySelector("#apiDot").classList.add(connected ? "online" : "offline");
      document.querySelector("#apiText").textContent = connected ? "API và database đang hoạt động" : "API hoạt động, cần kiểm tra database";
    }).catch(() => {
      document.querySelector("#apiDot").classList.add("offline");
      document.querySelector("#apiText").textContent = "Không kết nối được API";
    });

    if (accessToken) {
      document.querySelector("#tokenText").textContent = accessToken;
      document.querySelector("#userInfo").textContent = "Token còn trong phiên tab; đăng nhập lại để tải thông tin tài khoản.";
      document.querySelector("#userRole").textContent = "đã lưu";
      sessionPanel.classList.add("show");
    }
