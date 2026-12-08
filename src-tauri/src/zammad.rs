use crate::error::AppError;
use crate::models::{AuthSecret, ZammadOverview, ZammadUser};
use reqwest::{redirect::Policy, Client, RequestBuilder, StatusCode};
use std::time::Duration;
use url::Url;

fn default_scheme_for_input(trimmed: &str) -> &'static str {
    let host_part = trimmed
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    if host_part == "localhost"
        || host_part.ends_with(".local")
        || host_part.ends_with(".lan")
        || host_part.ends_with(".internal")
        || host_part.parse::<std::net::IpAddr>().is_ok()
    {
        "http"
    } else {
        "https"
    }
}

pub fn normalize_and_validate_server_url(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidUrl(
            "Inserisci l'indirizzo del server Zammad.".into(),
        ));
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        let scheme = default_scheme_for_input(trimmed);
        format!("{scheme}://{trimmed}")
    };

    let parsed = Url::parse(&candidate)
        .map_err(|e| AppError::InvalidUrl(format!("Formato URL non valido: {e}")))?;

    let scheme = parsed.scheme();
    if !matches!(scheme, "http" | "https") {
        return Err(AppError::InvalidUrl(
            "Protocollo non supportato: usa http:// (es. via VPN) oppure https://.".into(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("Host del server mancante.".into()))?;
    if host.is_empty() {
        return Err(AppError::InvalidUrl("Host del server mancante.".into()));
    }

    let mut clean = format!("{scheme}://{host}");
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
            if attempt.previous().len() >= 4 {
                attempt.stop()
            } else {
                // Allow HTTP (e.g. over VPN) and HTTPS, but block silent HTTPS -> HTTP downgrades.
                let downgraded = attempt.previous().iter().any(|u| u.scheme() == "https")
                    && attempt.url().scheme() == "http";
                if downgraded || !matches!(attempt.url().scheme(), "http" | "https") {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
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
        let req = req.header("Accept", "application/json");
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

fn format_error_chain(err: &dyn std::error::Error) -> String {
    let mut parts = vec![err.to_string()];
    let mut current = err.source();
    while let Some(source) = current {
        parts.push(source.to_string());
        current = source.source();
    }
    parts.join(" → ")
}

fn map_reqwest_error(err: reqwest::Error) -> AppError {
    let detail = format_error_chain(&err);
    if err.is_timeout() {
        return AppError::Network(format!(
            "Timeout di connessione verso il server Zammad (verifica URL o VPN): {detail}"
        ));
    }
    if err.is_connect() {
        return AppError::Network(format!(
            "Server Zammad non raggiungibile o certificato TLS non valido: {detail}"
        ));
    }
    AppError::Network(detail)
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
    fn accepts_http_and_https_and_normalizes_trailing_slash() {
        assert_eq!(
            normalize_and_validate_server_url("https://helpdesk.example.com/").unwrap(),
            "https://helpdesk.example.com"
        );
        assert_eq!(
            normalize_and_validate_server_url("http://192.168.7.29:8080/").unwrap(),
            "http://192.168.7.29:8080"
        );
        assert_eq!(
            normalize_and_validate_server_url("192.168.7.29:8080").unwrap(),
            "http://192.168.7.29:8080"
        );
        assert_eq!(
            normalize_and_validate_server_url("helpdesk.example.com:8443/zammad/").unwrap(),
            "https://helpdesk.example.com:8443/zammad"
        );
    }

    #[test]
    fn rejects_unsupported_schemes_and_empty_urls() {
        assert!(matches!(
            normalize_and_validate_server_url("ftp://helpdesk.example.com"),
            Err(AppError::InvalidUrl(_))
        ));
        assert!(matches!(
            normalize_and_validate_server_url("   "),
            Err(AppError::InvalidUrl(_))
        ));
    }
}
