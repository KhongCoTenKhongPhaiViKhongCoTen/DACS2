export interface AuthUser {
  id: number;
  email: string;
  display_name: string;
  role: string;
}

export interface RegisterRequest {
  email: string;
  password: string;
  display_name: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterResponse extends AuthUser {}

export interface LoginResponse {
  access_token: string;
  token_type: "Bearer";
  expires_in: number;
  user: AuthUser;
}

export interface HealthResponse {
  status: string;
  database: string;
}
