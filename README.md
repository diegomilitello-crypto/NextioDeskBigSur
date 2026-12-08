# Nextio Desk — macOS Big Sur Edition

Client desktop nativo (basato su **Tauri v2 + Rust + React**) per **Zammad**, progettato con compatibilità esplicita per **macOS Big Sur (11.0+)** su Mac **Intel** e **Apple Silicon** (`universal-apple-darwin`).

## Funzionalità implementate

- **Connessione diretta HTTPS obbligatoria**: verifica rigorosa `https://` (rifiuta `http://` e blocca eventuali redirect verso HTTP non cifrato) con supporto ai certificati TLS di sistema (`rustls-tls-native-roots`).
- **Autenticazione agente Zammad (`/api/v1/users/me`)**:
  - **Personal API Token** (`Authorization: Token token=...`) — consigliato
  - **Username / Email e Password** (HTTP Basic Auth)
- **Salvataggio sicuro nel Portachiavi di macOS (Keychain)**: i segreti (token API o password) vengono cifrati e salvati nel Portachiavi di sistema tramite il crate Rust `keyring`; su disco (`profiles.json`) restano solo i metadati non sensibili dei profili per il ripristino rapido.
