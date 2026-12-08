use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    Token,
    Basic,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthSecret {
    Token { token: String },
    Basic { username: String, password: String },
}

impl fmt::Debug for AuthSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthSecret::Token { .. } => f
                .debug_struct("AuthSecret::Token")
                .field("token", &"[REDACTED]")
                .finish(),
            AuthSecret::Basic { username, .. } => f
                .debug_struct("AuthSecret::Basic")
                .field("username", username)
                .field("password", &"[REDACTED]")
                .finish(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedProfileMetadata {
    pub id: String,
    pub label: String,
    pub server_url: String,
    #[serde(default)]
    pub proxy_url: Option<String>,
    pub auth_method: AuthMethod,
    pub username: Option<String>,
    pub agent_name: String,
    pub agent_email: Option<String>,
    pub last_connected_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectInput {
    pub server_url: String,
    #[serde(default)]
    pub proxy_url: Option<String>,
    pub auth_method: AuthMethod,
    pub token: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub profile_label: Option<String>,
    #[serde(default = "default_true")]
    pub remember_in_keychain: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZammadUser {
    pub id: u64,
    pub login: String,
    #[serde(default)]
    pub firstname: Option<String>,
    #[serde(default)]
    pub lastname: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub organization_id: Option<u64>,
    #[serde(default)]
    pub role_ids: Vec<u64>,
    #[serde(default)]
    pub group_ids: serde_json::Value,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub last_login: Option<String>,
}

impl ZammadUser {
    pub fn display_name(&self) -> String {
        let first = self.firstname.as_deref().unwrap_or("").trim();
        let last = self.lastname.as_deref().unwrap_or("").trim();
        let combined = format!("{first} {last}").trim().to_string();
        if !combined.is_empty() {
            combined
        } else if !self.login.trim().is_empty() {
            self.login.clone()
        } else {
            format!("Agente #{}", self.id)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZammadOverview {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub prio: Option<i64>,
    #[serde(default = "default_true")]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionSession {
    pub profile_id: Option<String>,
    pub server_url: String,
    #[serde(default)]
    pub proxy_url: Option<String>,
    pub auth_method: AuthMethod,
    pub saved_in_keychain: bool,
    pub user: ZammadUser,
    pub connected_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TestConnectionResult {
    pub ok: bool,
    pub server_url: String,
    pub user: ZammadUser,
    pub overviews_count: Option<usize>,
    pub latency_ms: u64,
}
