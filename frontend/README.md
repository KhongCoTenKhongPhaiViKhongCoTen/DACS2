# Frontend AlgoHub

Frontend dùng TypeScript thuần và Vite; chưa cần framework giao diện. Thư mục `src/features/auth` xử lý đăng ký/đăng nhập; có thể thêm code editor trong `src/features/editor` khi bắt đầu tính năng đó.

## Chạy thử

Mở hai cửa sổ PowerShell.

Ở cửa sổ thứ nhất, chạy backend từ `rs_judge`:

```powershell
Set-Location D:\DACS\2\project_2\rs_judge
cargo run
```

Ở cửa sổ thứ hai, chạy frontend:

```powershell
Set-Location D:\DACS\2\project_2\frontend
pnpm install
pnpm dev
```

Mở địa chỉ `http://127.0.0.1:5173`. Vite chuyển tiếp `/api` và `/health` tới backend ở cổng 3000.

## Kiểm tra và build

```powershell
pnpm check
pnpm build
```
