use crate::error::AppError;
use crate::models::{AuthSecret, ZammadOverview, ZammadUser};
use reqwest::{redirect::Policy, Client, RequestBuilder, StatusCode};
use std::time::Duration;
use url::Url;

pub fn normalize_and_validate_https_url(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidUrl(
            "Inserisci l'indirizzo del server Zammad.".into(),
        ));
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let parsed = Url::parse(&candidate)
        .map_err(|e| AppError::InvalidUrl(format!("Formato URL non valido: {e}")))?;

    if parsed.scheme() != "https" {
        return Err(AppError::HttpsRequired);
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("Host del server mancante.".into()))?;
    if host.is_empty() {
        return Err(AppError::InvalidUrl("Host del server mancante.".into()));
    }

    let mut clean = format!("https://{host}");
    if let Some(port) = parsed.port() {
        clean.push(':');
        clean.push_str(&port.to_string());
    }
    let path = parsed.path().trim_end_matches('/');
    if !path.is_empty() && path != "/" {
        clean.push_str(path);
    }

    Ok(clean)
}

#[derive(Clone)]
pub struct ZammadClient {
    http: Client,
}

impl ZammadClient {
    pub fn new() -> Result<Self, AppError> {
        let policy = Policy::custom(|attempt| {
            // Never allow redirects to downgrade from HTTPS to HTTP.
            if attempt.previous().len() >= 4 {
                attempt.stop()
            } else if attempt.url().scheme() == "https" {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });

        let http = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(20))
            .user_agent("NextioDesk-BigSur/0.1.0")
            .redirect(policy)
            .build()
            .map_err(|e| AppError::Network(e.to_string()))?;

        Ok(Self { http })
    }

    fn apply_auth(req: RequestBuilder, auth: &AuthSecret) -> RequestBuilder {
        let req = req
            .header("Accept", "application/json")
            .header("Content-Type", "application/json");
        match auth {
            AuthSecret::Token { token } => {
                req.header("Authorization", format!("Token token={}", token.trim()))
            }
            AuthSecret::Basic { username, password } => {
                req.basic_auth(username.trim(), Some(password))
            }
        }
    }

    pub async fn verify_agent(
        &self,
        base_url: &str,
        auth: &AuthSecret,
    ) -> Result<ZammadUser, AppError> {
        let endpoint = format!("{base_url}/api/v1/users/me");
        let resp = Self::apply_auth(self.http.get(&endpoint), auth)
            .send()
            .await
            .map_err(map_reqwest_error)?;

        let status = resp.status();
        if !status.is_success() {
            return Err(map_status_error(status, resp.text().await.ok()).await);
        }

        let user: ZammadUser = resp.json().await.map_err(|e| {
            AppError::Server(format!(
                "Impossibile leggere il profilo utente Zammad da /api/v1/users/me: {e}"
            ))
        })?;

        if !user.active {
            return Err(AppError::Forbidden(
                "Questo account Zammad risulta disattivato.".into(),
            ));
        }

        Ok(user)
    }

    pub async fn fetch_overviews(
        &self,
        base_url: &str,
        auth: &AuthSecret,
    ) -> Result<Vec<ZammadOverview>, AppError> {
        let endpoint = format!("{base_url}/api/v1/overviews");
        let resp = Self::apply_auth(self.http.get(&endpoint), auth)
            .send()
            .await
            .map_err(map_reqwest_error)?;

        let status = resp.status();
        if !status.is_success() {
            return Err(map_status_error(status, resp.text().await.ok()).await);
        }

        let mut overviews: Vec<ZammadOverview> = resp.json().await.map_err(|e| {
            AppError::Server(format!("Errore parsing overviews Zammad: {e}"))
        })?;
        overviews.retain(|o| o.active);
        overviews.sort_by_key(|o| o.prio.unwrap_or(i64::MAX));
        Ok(overviews)
    }
}

fn map_reqwest_error(err: reqwest::Error) -> AppError {
    if err.is_timeout() {
        return AppError::Network(
            "Timeout di connessione verso il server Zammad (verifica URL o VPN).".into(),
        );
    }
    if err.is_connect() {
        return AppError::Network(format!(
            "Server Zammad non raggiungibile o certificato TLS non valido: {err}"
        ));
    }
    AppError::Network(err.to_string())
}

async fn map_status_error(status: StatusCode, body: Option<String>) -> AppError {
    match status {
        StatusCode::UNAUTHORIZED => AppError::Unauthorized(
            "Credenziali o Token API non validi, oppure accesso API/Password disabilitato in Zammad."
                .into(),
        ),
        StatusCode::FORBIDDEN => AppError::Forbidden(
            "Accesso negato: verifica i permessi agente e i ruoli assegnati in Zammad.".into(),
        ),
        StatusCode::NOT_FOUND => AppError::Server(
            "Endpoint /api/v1/users/me non trovato (404). Verifica che l'URL punti a un'istanza Zammad."
                .into(),
        ),
        other => {
            let detail = body
                .unwrap_or_default()
                .chars()
                .take(180)
                .collect::<String>();
            AppError::Server(format!("HTTP {} — {}", other.as_u16(), detail))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_and_normalizes_trailing_slash() {
        assert_eq!(
            normalize_and_validate_https_url("https://helpdesk.example.com/").unwrap(),
            "https://helpdesk.example.com"
        );
        assert_eq!(
            normalize_and_validate_https_url("helpdesk.example.com:8443/zammad/").unwrap(),
            "https://helpdesk.example.com:8443/zammad"
        );
    }

    #[test]
    fn rejects_plain_http_and_empty_urls() {
        assert!(matches!(
            normalize_and_validate_https_url("http://helpdesk.example.com"),
            Err(AppError::HttpsRequired)
        ));
        assert!(matches!(
            normalize_and_validate_https_url("   "),
            Err(AppError::InvalidUrl(_))
        ));
    }
}
