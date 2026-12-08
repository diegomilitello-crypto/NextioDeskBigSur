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

pub fn normalize_optional_proxy_url(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };

    let parsed = Url::parse(&candidate)
        .map_err(|e| AppError::InvalidUrl(format!("Formato URL proxy non valido: {e}")))?;

    let scheme = parsed.scheme();
    if !matches!(scheme, "http" | "https") {
        return Err(AppError::InvalidUrl(
            "Protocollo proxy non supportato: usa http:// oppure https://.".into(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("Host del proxy mancante.".into()))?;
    if host.is_empty() {
        return Err(AppError::InvalidUrl("Host del proxy mancante.".into()));
    }

    let mut clean = format!("{scheme}://{host}");
    if let Some(port) = parsed.port() {
        clean.push(':');
        clean.push_str(&port.to_string());
    }

    Ok(Some(clean))
}

fn is_host_in_exceptions(host: &str, exceptions: &[String]) -> bool {
    let host_lower = host.to_ascii_lowercase();
    for pattern in exceptions {
        let p = pattern.trim().to_ascii_lowercase();
        if p.is_empty() {
            continue;
        }
        if p == host_lower {
            return true;
        }
        if let Some(suffix) = p.strip_prefix("*.") {
            if host_lower == suffix || host_lower.ends_with(&format!(".{suffix}")) {
                return true;
            }
        }
    }
    false
}

pub fn parse_scutil_proxy_output(output: &str, target_url: &str) -> Option<String> {
    let mut http_enable = false;
    let mut http_host = String::new();
    let mut http_port = String::new();
    let mut https_enable = false;
    let mut https_host = String::new();
    let mut https_port = String::new();
    let mut exceptions: Vec<String> = Vec::new();
    let mut in_exceptions = false;

    for line in output.lines() {
        let trimmed = line.trim();
        if in_exceptions {
            if trimmed == "}" {
                in_exceptions = false;
                continue;
            }
            if let Some((_, val)) = trimmed.split_once(':') {
                let entry = val.trim();
                if !entry.is_empty() {
                    exceptions.push(entry.to_string());
                }
            }
            continue;
        }

        if let Some((raw_key, raw_val)) = trimmed.split_once(':') {
            let key = raw_key.trim();
            let val = raw_val.trim();
            if key == "ExceptionsList" && val.starts_with("<array>") {
                in_exceptions = true;
                continue;
            }
            match key {
                "HTTPEnable" => http_enable = val == "1",
                "HTTPProxy" => http_host = val.to_string(),
                "HTTPPort" => http_port = val.to_string(),
                "HTTPSEnable" => https_enable = val == "1",
                "HTTPSProxy" => https_host = val.to_string(),
                "HTTPSPort" => https_port = val.to_string(),
                _ => {}
            }
        }
    }

    if let Ok(parsed) = Url::parse(target_url) {
        if let Some(host) = parsed.host_str() {
            if is_host_in_exceptions(host, &exceptions) {
                return None;
            }
        }
    }

    let is_https = target_url.trim_start().starts_with("https://");
    let (enabled, host, port) = if is_https && https_enable && !https_host.is_empty() {
        (true, https_host, https_port)
    } else if !is_https && http_enable && !http_host.is_empty() {
        (true, http_host, http_port)
    } else if is_https && http_enable && !http_host.is_empty() {
        (true, http_host, http_port)
    } else {
        (false, String::new(), String::new())
    };

    if !enabled {
        return None;
    }

    if port.is_empty() {
        Some(format!("http://{host}"))
    } else {
        Some(format!("http://{host}:{port}"))
    }
}

#[cfg(target_os = "macos")]
pub fn detect_macos_proxy_for_url(target_url: &str) -> Option<String> {
    let output = std::process::Command::new("scutil")
        .arg("--proxy")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_scutil_proxy_output(&stdout, target_url)
}

#[cfg(not(target_os = "macos"))]
pub fn detect_macos_proxy_for_url(_target_url: &str) -> Option<String> {
    None
}

#[derive(Clone, Default)]
pub struct ZammadClient;

impl ZammadClient {
    pub fn new() -> Result<Self, AppError> {
        Ok(Self)
    }

    fn build_http_client(
        target_url: &str,
        explicit_proxy: Option<&str>,
    ) -> Result<(Client, String), AppError> {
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

        let resolved_proxy = match explicit_proxy.map(str::trim).filter(|s| !s.is_empty()) {
            Some(p) => Some(p.to_string()),
            None => detect_macos_proxy_for_url(target_url),
        };

        let mut builder = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(20))
            .user_agent("NextioDesk-BigSur/0.1.0")
            .redirect(policy);

        let route_label = if let Some(proxy_url) = resolved_proxy {
            let proxy = reqwest::Proxy::all(&proxy_url).map_err(|e| {
                AppError::InvalidUrl(format!("URL proxy non valido ({proxy_url}): {e}"))
            })?;
            builder = builder.no_proxy().proxy(proxy);
            format!("via proxy {proxy_url}")
        } else {
            "connessione diretta".to_string()
        };

        let http = builder
            .build()
            .map_err(|e| AppError::Network(e.to_string()))?;

        Ok((http, route_label))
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
        proxy_url: Option<&str>,
        auth: &AuthSecret,
    ) -> Result<ZammadUser, AppError> {
        let endpoint = format!("{base_url}/api/v1/users/me");
        let (http, route_label) = Self::build_http_client(&endpoint, proxy_url)?;
        let resp = Self::apply_auth(http.get(&endpoint), auth)
            .send()
            .await
            .map_err(|e| map_reqwest_error(e, &route_label))?;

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
        proxy_url: Option<&str>,
        auth: &AuthSecret,
    ) -> Result<Vec<ZammadOverview>, AppError> {
        let endpoint = format!("{base_url}/api/v1/overviews");
        let (http, route_label) = Self::build_http_client(&endpoint, proxy_url)?;
        let resp = Self::apply_auth(http.get(&endpoint), auth)
            .send()
            .await
            .map_err(|e| map_reqwest_error(e, &route_label))?;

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

fn map_reqwest_error(err: reqwest::Error, route_label: &str) -> AppError {
    let detail = format_error_chain(&err);
    if err.is_timeout() {
        return AppError::Network(format!(
            "Timeout di connessione verso il server Zammad [{route_label}] (verifica URL, proxy o VPN): {detail}"
        ));
    }
    if err.is_connect() {
        return AppError::Network(format!(
            "Server Zammad non raggiungibile o certificato TLS non valido [{route_label}]: {detail}"
        ));
    }
    AppError::Network(format!("[{route_label}] {detail}"))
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

    #[test]
    fn normalizes_optional_proxy_url() {
        assert_eq!(normalize_optional_proxy_url(None).unwrap(), None);
        assert_eq!(normalize_optional_proxy_url(Some("   ")).unwrap(), None);
        assert_eq!(
            normalize_optional_proxy_url(Some("192.168.0.230:800")).unwrap(),
            Some("http://192.168.0.230:800".into())
        );
        assert_eq!(
            normalize_optional_proxy_url(Some("http://192.168.0.230:800/")).unwrap(),
            Some("http://192.168.0.230:800".into())
        );
    }

    #[test]
    fn parses_scutil_proxy_output_and_exceptions() {
        let sample = r#"
<dictionary> {
  ExceptionsList : <array> {
    0 : *.local
    1 : localhost
  }
  FTPPassive : 1
  HTTPEnable : 1
  HTTPPort : 800
  HTTPProxy : 192.168.0.230
  HTTPSEnable : 1
  HTTPSPort : 800
  HTTPSProxy : 192.168.0.230
}
"#;
        assert_eq!(
            parse_scutil_proxy_output(sample, "http://192.168.7.29:8080/api/v1/users/me"),
            Some("http://192.168.0.230:800".into())
        );
        assert_eq!(
            parse_scutil_proxy_output(sample, "https://helpdesk.example.com/api/v1/users/me"),
            Some("http://192.168.0.230:800".into())
        );
        assert_eq!(
            parse_scutil_proxy_output(sample, "http://zammad.local:8080/api/v1/users/me"),
            None
        );
    }
}
