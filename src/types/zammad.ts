export type AuthMethod = "token" | "basic";

export interface SavedProfileMetadata {
  id: string;
  label: string;
  server_url: string;
  proxy_url?: string | null;
  auth_method: AuthMethod;
  username: string | null;
  agent_name: string;
  agent_email: string | null;
  last_connected_at: string;
}

export interface ConnectInput {
  server_url: string;
  proxy_url?: string;
  auth_method: AuthMethod;
  token?: string;
  username?: string;
  password?: string;
  profile_label?: string;
  remember_in_keychain: boolean;
}

export interface ZammadUser {
  id: number;
  login: string;
  firstname: string | null;
  lastname: string | null;
  email: string | null;
  organization_id: number | null;
  role_ids: number[];
  group_ids: Record<string, string[]>;
  active: boolean;
  verified: boolean;
  last_login: string | null;
}

export interface ZammadOverview {
  id: number;
  name: string;
  link: string;
  prio: number | null;
  active: boolean;
}

export interface ConnectionSession {
  profile_id: string | null;
  server_url: string;
  proxy_url?: string | null;
  auth_method: AuthMethod;
  saved_in_keychain: boolean;
  user: ZammadUser;
  connected_at: string;
}

export interface TestConnectionResult {
  ok: boolean;
  server_url: string;
  user: ZammadUser;
  overviews_count: number | null;
  latency_ms: number;
}

export interface AppInvokeError {
  code: string;
  message: string;
}
