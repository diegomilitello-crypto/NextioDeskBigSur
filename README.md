# Nextio Desk — macOS Big Sur Edition

**Nextio Desk (macOS Big Sur Edition)** è un client desktop leggero per **Zammad**, realizzato con **Tauri v2** (Rust + React), progettato per offrire compatibilità nativa con **macOS Big Sur (11.0+)** sia su Mac **Intel** sia su **Apple Silicon**.

## A cosa serve

L'applicazione consente agli agenti di collegarsi direttamente alla propria istanza **Zammad** tramite un'interfaccia desktop dedicata, verificare la connessione e i permessi del profilo agente e consultare le **Overviews** attive, gestendo in modo sicuro gli accessi tramite il **Portachiavi di macOS (Keychain)**.

## A chi è dedicata

- **Agenti e team di helpdesk che usano Zammad su macOS Big Sur (11.0+)** e cercano un client desktop compatibile con Mac meno recenti (Intel) o Apple Silicon.
- **Utenti e aziende con Zammad in rete privata o VPN**: oltre alle istanze pubbliche in `https://`, l'app supporta connessioni `http://` verso server interni o raggiungibili tramite VPN aziendale.
- **Chi gestisce più account o istanze Zammad** e desidera salvare le credenziali in sicurezza nel Portachiavi di sistema per accedere con un clic.

## Funzionalità principali

- **Connessione diretta `HTTPS` o `HTTP` (LAN / VPN)**: supporta sia server Zammad pubblici con TLS di sistema sia server locali/VPN in `http://`, prevenendo downgrade silenziosi da HTTPS a HTTP.
- **Autenticazione agente (`/api/v1/users/me`)**:
  - **Personal API Token** *(consigliato)*
  - **Username / Email e Password** (HTTP Basic Auth)
- **Test di connessione integrato**: controlla la raggiungibilità del server, la latenza e i permessi dell'agente prima di avviare la sessione.
- **Salvataggio sicuro nel Portachiavi di macOS (Keychain)**: token e password vengono conservati nel Keychain di sistema; localmente restano soltanto i metadati non sensibili per mostrare l'elenco delle connessioni salvate e consentire l'accesso rapido o la rimozione in qualsiasi momento.
- **Vista profilo e Overviews live**: mostra protocollo attivo, dettagli dell'account agente (nome, login, email, ID, ruoli e gruppi) ed elenco aggiornato delle Overviews Zammad (`/api/v1/overviews`).

## Download

Scarica l'ultima versione per macOS Big Sur (`.dmg` o `.app.zip`) dalla pagina delle release:

👉 **[Scarica Nextio Desk per macOS](https://github.com/diegomilitello-crypto/NextioDeskBigSur/releases/latest)**

## Requisiti e primo avvio su macOS

- **Sistema operativo**: macOS Big Sur 11.0 o successivo (Mac Intel e Apple Silicon).
- **Primo avvio**: se la build scaricata non è firmata con Apple Developer ID, al primo avvio su macOS fai clic destro sull'app → **Apri** (oppure consenti l'esecuzione da *Preferenze di Sistema → Sicurezza e Privacy*).
