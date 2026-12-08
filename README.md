# Nextio Desk — macOS Big Sur Edition

Client desktop nativo (basato su **Tauri v2 + Rust + React**) per **Zammad**, progettato con compatibilità esplicita per **macOS Big Sur (11.0+)** su Mac **Intel** e **Apple Silicon** (`universal-apple-darwin`).

## Funzionalità implementate

- **Connessione diretta HTTPS o HTTP (VPN / rete privata)**: supporta sia server Zammad pubblici in `https://` (con certificati di sistema tramite `rustls-tls-native-roots`) sia istanze interne raggiungibili via VPN in `http://`, bloccando comunque downgrade silenziosi da HTTPS a HTTP.
- **Autenticazione agente Zammad (`/api/v1/users/me`)**:
  - **Personal API Token** (`Authorization: Token token=...`) — consigliato
  - **Username / Email e Password** (HTTP Basic Auth)
- **Salvataggio sicuro nel Portachiavi di macOS (Keychain)**: i segreti (token API o password) vengono cifrati e salvati nel Portachiavi di sistema tramite il crate Rust `keyring`; su disco (`profiles.json`) restano solo i metadati non sensibili dei profili per il ripristino rapido.
- **Test connessione & Overviews live**: verifica della latenza e dei permessi agente con lettura immediata delle overviews attive (`/api/v1/overviews`).

## Come generare `.app` e `.dmg` per macOS Big Sur con GitHub Actions

Su questa macchina Windows non sono presenti Xcode/Rust/Node, quindi la compilazione avviene automaticamente sul runner macOS di GitHub:

1. Crea un repository su GitHub e carica questa cartella (`NextioDeskBigSur`).
2. Vai su **Actions** → **Build macOS Big Sur (.app & .dmg)** → clicca **Run workflow** (oppure fai un `git push` su `main`).
3. Al termine della pipeline (pochi minuti), nella sezione **Artifacts** della run troverai:
   - il file **`.dmg`** universale (Intel + Apple Silicon, `MACOSX_DEPLOYMENT_TARGET=11.0`)
   - l'archivio **`.app.zip`** pronto all'uso.

> Nota su macOS: trattandosi di una build non firmata con Apple Developer ID, al primo avvio su Big Sur fai clic destro sull'app → **Apri** (oppure consenti in *Preferenze di Sistema → Sicurezza e Privacy*).
