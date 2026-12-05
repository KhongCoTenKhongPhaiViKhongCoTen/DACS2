import type {
  HealthResponse,
  LoginRequest,
  LoginResponse,
  RegisterRequest,
  RegisterResponse,
} from "./types";

export class ApiError extends Error {
  constructor(readonly status: number) {
    super(`API trả về HTTP ${status}`);
    this.name = "ApiError";
  }
}

async function postJson<T>(url: string, body: unknown): Promise<T> {
  const response = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

  if (!response.ok) {
    throw new ApiError(response.status);
  }

  return (await response.json()) as T;
}

export function registerUser(input: RegisterRequest): Promise<RegisterResponse> {
  return postJson("/api/v1/auth/register", input);
}

export function loginUser(input: LoginRequest): Promise<LoginResponse> {
  return postJson("/api/v1/auth/login", input);
}

export async function checkHealth(): Promise<HealthResponse> {
  const response = await fetch("/health");
  if (!response.ok) {
    throw new ApiError(response.status);
  }
  return (await response.json()) as HealthResponse;
}
