import { useEffect, useState } from "react";
import {
  CheckCircle2,
  KeyRound,
  Layers,
  Lock,
  LogOut,
  RefreshCw,
  ShieldCheck,
  Trash2,
  User,
} from "lucide-react";
import type { ConnectionSession, ZammadOverview } from "../types/zammad";
import {
  deleteProfile,
  fetchAgentOverviews,
  formatApiError,
  logoutSession,
} from "../services/tauriApi";

interface WorkspaceViewProps {
  session: ConnectionSession;
  onDisconnected: () => Promise<void>;
}

export function WorkspaceView({ session, onDisconnected }: WorkspaceViewProps) {
  const [overviews, setOverviews] = useState<ZammadOverview[]>([]);
  const [loadingOverviews, setLoadingOverviews] = useState(true);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [keychainSaved, setKeychainSaved] = useState(session.saved_in_keychain);

  const loadOverviews = async () => {
    setLoadingOverviews(true);
    setErrorMsg(null);
    try {
      const items = await fetchAgentOverviews();
      setOverviews(items);
    } catch (err) {
      setErrorMsg(formatApiError(err));
    } finally {
      setLoadingOverviews(false);
    }
  };

  useEffect(() => {
    loadOverviews();
  }, [session.server_url, session.connected_at]);

  const handleLogout = async () => {
    await logoutSession();
    await onDisconnected();
  };

  const handleForgetKeychain = async () => {
    if (!session.profile_id) return;
    await deleteProfile(session.profile_id);
    setKeychainSaved(false);
  };

  const fullName =
    [session.user.firstname, session.user.lastname]
      .filter(Boolean)
      .join(" ")
      .trim() || session.user.login;

  const groupCount = Object.keys(session.user.group_ids || {}).length;

  const isHttps = session.server_url.startsWith("https://");

  return (
    <div className="workspace-shell">
      <aside className="workspace-sidebar">
        <div className="server-status-card">
          <div className="status-row">
            <span className="status-dot online" />
            <span className="status-label">
              {isHttps ? "Connesso via HTTPS" : "Connesso via HTTP (VPN)"}
            </span>
          </div>
          <div className="mono server-host">{session.server_url}</div>
          {session.proxy_url && (
            <div className="mono small muted">Proxy: {session.proxy_url}</div>
          )}
          <div className="keychain-pill">
            <KeyRound size={13} />
            {keychainSaved
              ? "Credenziali protette nel Portachiavi"
              : "Sessione solo in memoria"}
          </div>
        </div>

        <div className="sidebar-section-header">
          <span>Overviews Zammad</span>
          <button
            type="button"
            className="icon-btn"
            onClick={loadOverviews}
            title="Aggiorna"
          >
            <RefreshCw size={13} className={loadingOverviews ? "spin" : ""} />
          </button>
        </div>

        <div className="overview-list">
          {loadingOverviews ? (
            <div className="muted small">Caricamento overviews...</div>
          ) : overviews.length === 0 ? (
            <div className="muted small">Nessuna overview attiva trovata.</div>
          ) : (
            overviews.map((item) => (
              <div key={item.id} className="overview-item">
                <Layers size={14} />
                <span>{item.name}</span>
              </div>
            ))
          )}
        </div>

        <div className="sidebar-footer">
          {keychainSaved && session.profile_id && (
            <button
              type="button"
              className="btn ghost danger"
              onClick={handleForgetKeychain}
            >
              <Trash2 size={14} />
              Rimuovi dal Portachiavi
            </button>
          )}
          <button type="button" className="btn secondary" onClick={handleLogout}>
            <LogOut size={14} />
            Disconnetti / Cambia account
          </button>
        </div>
      </aside>

      <main className="workspace-main">
        <div className="workspace-hero">
          <div className="hero-icon">
            <ShieldCheck size={28} />
          </div>
          <div>
            <h2>Connessione Zammad attiva</h2>
            <p className="muted">
              Autenticazione verificata su <code>/api/v1/users/me</code> con{" "}
              {session.auth_method === "token"
                ? "Personal API Token"
                : "HTTP Basic Auth"}
              .
            </p>
          </div>
        </div>

        {errorMsg && (
          <div className="alert error" role="alert">
            <span>{errorMsg}</span>
          </div>
        )}

        <div className="info-grid">
          <div className="info-card">
            <div className="info-card-title">
              <User size={16} />
              <span>Profilo Agente</span>
            </div>
            <dl className="kv-list">
              <div>
                <dt>Nome</dt>
                <dd>{fullName}</dd>
              </div>
              <div>
                <dt>Login</dt>
                <dd className="mono">{session.user.login}</dd>
              </div>
              <div>
                <dt>Email</dt>
                <dd>{session.user.email || "—"}</dd>
              </div>
              <div>
                <dt>ID Utente</dt>
                <dd>#{session.user.id}</dd>
              </div>
            </dl>
          </div>

          <div className="info-card">
            <div className="info-card-title">
              <Lock size={16} />
              <span>Sicurezza & Permessi</span>
            </div>
            <dl className="kv-list">
              <div>
                <dt>Protocollo</dt>
                <dd className="ok-text">
                  <CheckCircle2 size={14} />{" "}
                  {isHttps ? "HTTPS TLS verificato" : "HTTP (rete privata / VPN)"}
                </dd>
              </div>
              <div>
                <dt>Ruoli assegnati</dt>
                <dd>{session.user.role_ids.length} ruoli</dd>
              </div>
              <div>
                <dt>Gruppi visibili</dt>
                <dd>{groupCount} gruppi</dd>
              </div>
              <div>
                <dt>Stato account</dt>
                <dd>{session.user.active ? "Attivo" : "Disattivato"}</dd>
              </div>
            </dl>
          </div>
        </div>
      </main>
    </div>
  );
}
