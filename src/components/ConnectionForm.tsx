import { useEffect, useMemo, useState, type FormEvent } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Eye,
  EyeOff,
  KeyRound,
  Lock,
  RefreshCw,
  Server,
  ShieldCheck,
  Trash2,
  UserCheck,
} from "lucide-react";
import type {
  AuthMethod,
  ConnectInput,
  ConnectionSession,
  SavedProfileMetadata,
  TestConnectionResult,
} from "../types/zammad";
import {
  connectZammad,
  deleteProfile,
  detectSystemProxy,
  formatApiError,
  reconnectProfile,
  testConnection,
} from "../services/tauriApi";

interface ConnectionFormProps {
  profiles: SavedProfileMetadata[];
  onConnected: (session: ConnectionSession) => void;
  onProfilesChanged: () => Promise<void>;
}

function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleString("it-IT", {
    day: "2-digit",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function ConnectionForm({
  profiles,
  onConnected,
  onProfilesChanged,
}: ConnectionFormProps) {
  const [serverUrl, setServerUrl] = useState("");
  const [proxyUrl, setProxyUrl] = useState("");
  const [detectedProxy, setDetectedProxy] = useState<string | null>(null);
  const [authMethod, setAuthMethod] = useState<AuthMethod>("token");
  const [token, setToken] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [profileLabel, setProfileLabel] = useState("");
  const [rememberInKeychain, setRememberInKeychain] = useState(true);
  const [showSecret, setShowSecret] = useState(false);

  const [busyAction, setBusyAction] = useState<
    null | "connect" | "test" | string
  >(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<TestConnectionResult | null>(
    null
  );

  const protocolMode = useMemo(() => {
    const trimmed = serverUrl.trim().toLowerCase();
    if (trimmed.startsWith("https://")) return "https";
    if (trimmed.startsWith("http://")) return "http";
    return "auto";
  }, [serverUrl]);

  useEffect(() => {
    const trimmed = serverUrl.trim();
    if (!trimmed) {
      setDetectedProxy(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      detectSystemProxy(trimmed)
        .then((found) => {
          if (!cancelled) {
            setDetectedProxy(found ?? null);
          }
        })
        .catch(() => {
          if (!cancelled) {
            setDetectedProxy(null);
          }
        });
    }, 250);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [serverUrl]);

  const buildPayload = (): ConnectInput => ({
    server_url: serverUrl,
    proxy_url: proxyUrl.trim() || undefined,
    auth_method: authMethod,
    token: authMethod === "token" ? token : undefined,
    username: authMethod === "basic" ? username : undefined,
    password: authMethod === "basic" ? password : undefined,
    profile_label: profileLabel.trim() || undefined,
    remember_in_keychain: rememberInKeychain,
  });

  const handleTest = async () => {
    setErrorMsg(null);
    setTestResult(null);
    setBusyAction("test");
    try {
      const result = await testConnection(buildPayload());
      setTestResult(result);
    } catch (err) {
      setErrorMsg(formatApiError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleConnect = async (event: FormEvent) => {
    event.preventDefault();
    setErrorMsg(null);
    setTestResult(null);
    setBusyAction("connect");
    try {
      const session = await connectZammad(buildPayload());
      await onProfilesChanged();
      onConnected(session);
    } catch (err) {
      setErrorMsg(formatApiError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleReconnect = async (profileId: string) => {
    setErrorMsg(null);
    setTestResult(null);
    setBusyAction(profileId);
    try {
      const session = await reconnectProfile(profileId);
      await onProfilesChanged();
      onConnected(session);
    } catch (err) {
      setErrorMsg(formatApiError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleDeleteProfile = async (
    event: React.MouseEvent,
    profileId: string
  ) => {
    event.stopPropagation();
    setErrorMsg(null);
    try {
      await deleteProfile(profileId);
      await onProfilesChanged();
    } catch (err) {
      setErrorMsg(formatApiError(err));
    }
  };

  return (
    <div className="login-shell">
      <aside className="saved-sidebar">
        <div className="brand-block">
          <div className="brand-badge">
            <ShieldCheck size={22} />
          </div>
          <div>
            <h1>Nextio Desk</h1>
            <p className="muted small">Client Zammad per macOS Big Sur</p>
          </div>
        </div>

        <div className="sidebar-section-header">
          <span>Connessioni salvate</span>
          <span className="pill-count">{profiles.length}</span>
        </div>

        {profiles.length === 0 ? (
          <div className="empty-profiles">
            <KeyRound size={20} />
            <p>
              Nessun account salvato nel Portachiavi. Configura il tuo server
              Zammad (HTTPS o HTTP su VPN) qui accanto.
            </p>
          </div>
        ) : (
          <div className="profile-list">
            {profiles.map((profile) => {
              const isLoading = busyAction === profile.id;
              return (
                <div
                  key={profile.id}
                  className="profile-card"
                  role="button"
                  tabIndex={0}
                  onClick={() => handleReconnect(profile.id)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      handleReconnect(profile.id);
                    }
                  }}
                >
                  <div className="profile-card-top">
                    <div className="profile-title-row">
                      <span className="status-dot" />
                      <strong>{profile.label}</strong>
                    </div>
                    <button
                      type="button"
                      className="icon-danger-btn"
                      title="Rimuovi dal Portachiavi"
                      onClick={(e) => handleDeleteProfile(e, profile.id)}
                    >
                      <Trash2 size={14} />
                    </button>
                  </div>
                  <div className="profile-meta">
                    <span>{profile.agent_name}</span>
                    <span className="mono">{profile.server_url}</span>
                    <span className="profile-sub">
                      {profile.auth_method === "token"
                        ? "Token API"
                        : "Username & Password"}{" "}
                      · {formatDate(profile.last_connected_at)}
                    </span>
                  </div>
                  <div className="profile-action-row">
                    <span className="reconnect-hint">
                      {isLoading ? (
                        <>
                          <RefreshCw size={13} className="spin" /> Connessione...
                        </>
                      ) : (
                        "Clicca per accedere dal Portachiavi →"
                      )}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </aside>

      <main className="login-main">
        <form className="connection-card" onSubmit={handleConnect}>
          <div className="card-header">
            <h2>Connessione diretta a Zammad</h2>
            <p>
              Collegati al tuo server Zammad via HTTPS o HTTP (es. su rete VPN).
              I segreti vengono salvati esclusivamente nel Portachiavi di macOS
              (Keychain).
            </p>
          </div>

          <div className="form-field">
            <label htmlFor="server-url">URL Server Zammad</label>
            <div className="input-with-icon">
              <Server size={16} />
              <input
                id="server-url"
                type="text"
                placeholder="https://helpdesk.esempio.it o http://IP:8080"
                value={serverUrl}
                onChange={(e) => setServerUrl(e.target.value)}
                autoComplete="url"
                required
              />
              <span
                className={`https-pill ${protocolMode === "https" ? "secure" : "warn"}`}
              >
                <Lock size={12} />
                {protocolMode === "https"
                  ? "HTTPS"
                  : protocolMode === "http"
                    ? "HTTP · LAN/VPN"
                    : "HTTP / HTTPS"}
              </span>
            </div>
            {protocolMode === "http" && (
              <span className="field-hint">
                Modalità <code>http://</code> attiva per VPN aziendale o rete
                LAN privata.
              </span>
            )}
          </div>

          <div className="form-field">
            <label htmlFor="proxy-url">Proxy HTTP/HTTPS (opzionale)</label>
            <input
              id="proxy-url"
              type="text"
              placeholder="Automatico (proxy macOS/VPN) o http://proxy:porta"
              value={proxyUrl}
              onChange={(e) => setProxyUrl(e.target.value)}
              autoComplete="off"
            />
            {detectedProxy && !proxyUrl.trim() && (
              <span className="field-hint">
                Proxy macOS/VPN rilevato automaticamente:{" "}
                <code>{detectedProxy}</code>
              </span>
            )}
          </div>

          <div className="form-field">
            <label>Metodo di autenticazione agente</label>
            <div className="segmented-control" role="tablist">
              <button
                type="button"
                role="tab"
                aria-selected={authMethod === "token"}
                className={authMethod === "token" ? "active" : ""}
                onClick={() => {
                  setAuthMethod("token");
                  setErrorMsg(null);
                  setTestResult(null);
                }}
              >
                <KeyRound size={14} />
                Personal API Token (Consigliato)
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={authMethod === "basic"}
                className={authMethod === "basic" ? "active" : ""}
                onClick={() => {
                  setAuthMethod("basic");
                  setErrorMsg(null);
                  setTestResult(null);
                }}
              >
                <UserCheck size={14} />
                Username & Password
              </button>
            </div>
          </div>

          {authMethod === "token" ? (
            <div className="form-field">
              <label htmlFor="api-token">Personal Access Token</label>
              <div className="input-with-icon">
                <KeyRound size={16} />
                <input
                  id="api-token"
                  type={showSecret ? "text" : "password"}
                  placeholder="Incolla il token generato in Zammad → Profilo → Token Access"
                  value={token}
                  onChange={(e) => setToken(e.target.value)}
                  autoComplete="off"
                />
                <button
                  type="button"
                  className="toggle-secret-btn"
                  onClick={() => setShowSecret((prev) => !prev)}
                  title={showSecret ? "Nascondi" : "Mostra"}
                >
                  {showSecret ? <EyeOff size={15} /> : <Eye size={15} />}
                </button>
              </div>
            </div>
          ) : (
            <div className="two-col">
              <div className="form-field">
                <label htmlFor="zammad-user">Username o Email Agente</label>
                <input
                  id="zammad-user"
                  type="text"
                  placeholder="agente@azienda.it"
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  autoComplete="username"
                />
              </div>
              <div className="form-field">
                <label htmlFor="zammad-pass">Password</label>
                <div className="input-with-icon">
                  <input
                    id="zammad-pass"
                    type={showSecret ? "text" : "password"}
                    placeholder="Password Zammad"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    autoComplete="current-password"
                  />
                  <button
                    type="button"
                    className="toggle-secret-btn"
                    onClick={() => setShowSecret((prev) => !prev)}
                    title={showSecret ? "Nascondi" : "Mostra"}
                  >
                    {showSecret ? <EyeOff size={15} /> : <Eye size={15} />}
                  </button>
                </div>
              </div>
            </div>
          )}

          <div className="form-field">
            <label htmlFor="profile-label">Nome profilo (opzionale)</label>
            <input
              id="profile-label"
              type="text"
              placeholder="Es. Helpdesk Produzione"
              value={profileLabel}
              onChange={(e) => setProfileLabel(e.target.value)}
            />
          </div>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={rememberInKeychain}
              onChange={(e) => setRememberInKeychain(e.target.checked)}
            />
            <span>
              Salva le credenziali in sicurezza nel{" "}
              <strong>Portachiavi di macOS (Keychain)</strong>
            </span>
          </label>

          {errorMsg && (
            <div className="alert error" role="alert">
              <AlertCircle size={16} />
              <span>{errorMsg}</span>
            </div>
          )}

          {testResult && (
            <div className="alert success" role="status">
              <CheckCircle2 size={16} />
              <div>
                <strong>Connessione verificata ({testResult.latency_ms} ms)</strong>
                <div className="small">
                  Agente: {testResult.user.firstname} {testResult.user.lastname}{" "}
                  ({testResult.user.login})
                  {testResult.overviews_count !== null
                    ? ` · ${testResult.overviews_count} overviews accessibili`
                    : ""}
                </div>
              </div>
            </div>
          )}

          <div className="form-actions">
            <button
              type="button"
              className="btn secondary"
              disabled={busyAction !== null}
              onClick={handleTest}
            >
              {busyAction === "test" ? (
                <>
                  <RefreshCw size={14} className="spin" /> Verifica in corso...
                </>
              ) : (
                "Testa connessione"
              )}
            </button>
            <button
              type="submit"
              className="btn primary"
              disabled={busyAction !== null}
            >
              {busyAction === "connect" ? (
                <>
                  <RefreshCw size={14} className="spin" /> Connessione...
                </>
              ) : (
                "Connetti a Zammad"
              )}
            </button>
          </div>
        </form>
      </main>
    </div>
  );
}
