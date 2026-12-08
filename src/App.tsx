import { useCallback, useEffect, useState } from "react";
import { ConnectionForm } from "./components/ConnectionForm";
import { WorkspaceView } from "./components/WorkspaceView";
import {
  getActiveSession,
  listProfiles,
} from "./services/tauriApi";
import type {
  ConnectionSession,
  SavedProfileMetadata,
} from "./types/zammad";

export function App() {
  const [profiles, setProfiles] = useState<SavedProfileMetadata[]>([]);
  const [session, setSession] = useState<ConnectionSession | null>(null);
  const [initializing, setInitializing] = useState(true);

  const refreshProfiles = useCallback(async () => {
    try {
      const items = await listProfiles();
      setProfiles(items);
    } catch {
      setProfiles([]);
    }
  }, []);

  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        const [active, saved] = await Promise.all([
          getActiveSession(),
          listProfiles(),
        ]);
        if (!mounted) return;
        setSession(active);
        setProfiles(saved);
      } finally {
        if (mounted) {
          setInitializing(false);
        }
      }
    })();

    return () => {
      mounted = false;
    };
  }, []);

  const handleDisconnected = async () => {
    setSession(null);
    await refreshProfiles();
  };

  return (
    <div className="app-frame">
      <header className="titlebar" data-tauri-drag-region>
        <div className="titlebar-content" data-tauri-drag-region>
          <span className="titlebar-title" data-tauri-drag-region>
            Nextio Desk
          </span>
          <span className="titlebar-badge">macOS Big Sur Edition</span>
        </div>
      </header>

      <div className="app-body">
        {initializing ? (
          <div className="splash-loader">Inizializzazione Portachiavi...</div>
        ) : session ? (
          <WorkspaceView
            session={session}
            onDisconnected={handleDisconnected}
          />
        ) : (
          <ConnectionForm
            profiles={profiles}
            onConnected={setSession}
            onProfilesChanged={refreshProfiles}
          />
        )}
      </div>
    </div>
  );
}

export default App;
