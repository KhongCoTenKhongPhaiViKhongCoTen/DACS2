const form = document.getElementById("registerForm");
const errorBox = document.getElementById("error");
const button = document.getElementById("registerButton");

function showError(text) {
  errorBox.textContent = text;
  errorBox.hidden = false;
}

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

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  errorBox.hidden = true;
  const displayName = document.getElementById("displayName").value.trim();
  const email = document.getElementById("email");
  const password = document.getElementById("password").value;
  const confirmation = document.getElementById("confirmPassword").value;

  if (!displayName) return showError("Hãy nhập tên hiển thị.");
  if (!email.checkValidity()) return showError("Hãy nhập địa chỉ email hợp lệ.");
  if ([...password].length < 12 || new TextEncoder().encode(password).length > 128) {
    return showError("Mật khẩu cần ít nhất 12 ký tự; tối đa 128 byte.");
  }
  if (password !== confirmation) return showError("Hai mật khẩu chưa trùng khớp.");

  button.disabled = true;
  button.innerHTML = "<span>Đang tạo tài khoản…</span><span aria-hidden=\"true\">···</span>";
  try {
    const response = await fetch("/api/v1/auth/register", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email: email.value.trim(), password, display_name: displayName }),
    });
    if (!response.ok) {
      if (response.status === 409) throw new Error("Email này đã được đăng ký. Hãy dùng email khác.");
      if (response.status === 400) throw new Error("Thông tin chưa hợp lệ. Hãy kiểm tra lại các ô đã nhập.");
      throw new Error(`Tạo tài khoản chưa thành công (HTTP ${response.status}).`);
    }
    window.location.replace("/login?registered=1");
  } catch (error) {
    showError(error instanceof TypeError ? "Không kết nối được server. Hãy kiểm tra server có đang chạy không." : error.message);
  } finally {
    button.disabled = false;
    button.innerHTML = "<span>Tạo tài khoản</span><span aria-hidden=\"true\">→</span>";
  }
});
