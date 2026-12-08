use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("URL del server non valido: {0}")]
    InvalidUrl(String),

    #[error("È richiesta una connessione HTTPS sicura (`https://`). HTTP non è consentito.")]
    HttpsRequired,

    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    Unauthorized(String),

    #[error("{0}")]
    Forbidden(String),

    #[error("Errore di rete o TLS durante la connessione a Zammad: {0}")]
    Network(String),

    #[error("Risposta inattesa dal server Zammad: {0}")]
    Server(String),

    #[error("Credenziali non trovate nel Portachiavi: {0}")]
    KeychainNotFound(String),

    #[error("Errore Portachiavi di sistema: {0}")]
    Keychain(String),

    #[error("Errore interno di archiviazione: {0}")]
    Storage(String),

    #[error("Nessuna sessione attiva.")]
    NotConnected,
}

#[derive(Serialize)]
struct SerializedError<'a> {
    code: &'a str,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            AppError::InvalidUrl(_) => "invalid_url",
            AppError::HttpsRequired => "https_required",
            AppError::Validation(_) => "validation",
            AppError::Unauthorized(_) => "unauthorized",
            AppError::Forbidden(_) => "forbidden",
            AppError::Network(_) => "network",
            AppError::Server(_) => "server",
            AppError::KeychainNotFound(_) => "keychain_not_found",
            AppError::Keychain(_) => "keychain",
            AppError::Storage(_) => "storage",
            AppError::NotConnected => "not_connected",
        };

        SerializedError {
            code,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
