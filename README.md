# Nextio Desk — macOS Big Sur Edition

Client desktop nativo (basato su **Tauri v2 + Rust + React**) per **Zammad**, progettato con compatibilità esplicita per **macOS Big Sur (11.0+)** su Mac **Intel** e **Apple Silicon** (`universal-apple-darwin`).

## Funzionalità implementate

- **Connessione diretta HTTPS o HTTP (VPN / rete privata)**: supporta sia server Zammad pubblici in `https://` (con certificati di sistema tramite `rustls-tls-native-roots`) sia istanze interne raggiungibili via VPN in `http://`, bloccando comunque downgrade silenziosi da HTTPS a HTTP.
- **Autenticazione agente Zammad (`/api/v1/users/me`)**:
  - **Personal API Token** (`Authorization: Token token=...`) — consigliato
  - **Username / Email e Password** (HTTP Basic Auth)
- **Salvataggio sicuro nel Portachiavi di macOS (Keychain)**: i segreti (token API o password) vengono cifrati e salvati nel Portachiavi di sistema tramite il crate Rust `keyring`; su disco (`profiles.json`) restano solo i metadati non sensibili dei profili per il ripristino rapido.
