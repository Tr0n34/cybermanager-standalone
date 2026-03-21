export interface AuthSession {
  username: string;
  displayName: string;
  roles: string[];
  authenticated: boolean;
}

export interface LoginPayload {
  username: string;
  password: string;
}
