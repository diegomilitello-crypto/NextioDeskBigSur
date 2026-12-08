import { invoke } from "@tauri-apps/api/core";
import type {
  AppInvokeError,
  ConnectInput,
  ConnectionSession,
  SavedProfileMetadata,
  TestConnectionResult,
  ZammadOverview,
} from "../types/zammad";

export function formatApiError(err: unknown): string {
  if (typeof err === "string") {
    return err;
  }
  if (err && typeof err === "object" && "message" in err) {
    const typed = err as Partial<AppInvokeError>;
    if (typeof typed.message === "string" && typed.message.trim()) {
      return typed.message;
    }
  }
  return "Errore imprevisto durante la comunicazione con il backend.";
}

export async function detectSystemProxy(
  serverUrl: string
): Promise<string | null> {
  return invoke<string | null>("detect_system_proxy", { serverUrl });
}

export async function listProfiles(): Promise<SavedProfileMetadata[]> {
  return invoke<SavedProfileMetadata[]>("list_profiles");
}

export async function testConnection(
  input: ConnectInput
): Promise<TestConnectionResult> {
  return invoke<TestConnectionResult>("test_connection", { input });
}

export async function connectZammad(
  input: ConnectInput
): Promise<ConnectionSession> {
  return invoke<ConnectionSession>("connect_zammad", { input });
}

export async function reconnectProfile(
  profileId: string
): Promise<ConnectionSession> {
  return invoke<ConnectionSession>("reconnect_profile", { profileId });
}

export async function deleteProfile(profileId: string): Promise<void> {
  return invoke<void>("delete_profile", { profileId });
}

export async function logoutSession(): Promise<void> {
  return invoke<void>("logout_session");
}

export async function getActiveSession(): Promise<ConnectionSession | null> {
  return invoke<ConnectionSession | null>("get_active_session");
}

export async function fetchAgentOverviews(): Promise<ZammadOverview[]> {
  return invoke<ZammadOverview[]>("fetch_agent_overviews");
}
