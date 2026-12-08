use crate::error::AppError;
use crate::keychain;
use crate::models::{
    AuthMethod, AuthSecret, ConnectInput, ConnectionSession, SavedProfileMetadata,
    TestConnectionResult, ZammadOverview,
};
use crate::zammad::{
    detect_macos_proxy_for_url, normalize_and_validate_server_url, normalize_optional_proxy_url,
    ZammadClient,
};
use chrono::Utc;
use std::time::Instant;
use tauri::{AppHandle, State};
use tokio::sync::Mutex;

pub struct ActiveRuntimeSession {
    pub session: ConnectionSession,
    pub secret: AuthSecret,
}

pub struct AppState {
    pub client: ZammadClient,
    pub active: Mutex<Option<ActiveRuntimeSession>>,
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            client: ZammadClient::new()?,
            active: Mutex::new(None),
        })
    }
}

fn build_secret(input: &ConnectInput) -> Result<AuthSecret, AppError> {
    match input.auth_method {
        AuthMethod::Token => {
            let token = input.token.as_deref().unwrap_or("").trim();
            if token.is_empty() {
                return Err(AppError::Validation(
                    "Inserisci il Personal API Token generato in Zammad.".into(),
                ));
            }
            Ok(AuthSecret::Token {
                token: token.to_string(),
            })
        }
        AuthMethod::Basic => {
            let username = input.username.as_deref().unwrap_or("").trim();
            let password = input.password.as_deref().unwrap_or("");
            if username.is_empty() || password.is_empty() {
                return Err(AppError::Validation(
                    "Inserisci sia lo username/email che la password dell'agente.".into(),
                ));
            }
            Ok(AuthSecret::Basic {
                username: username.to_string(),
                password: password.to_string(),
            })
        }
    }
}

fn default_label(server_url: &str, custom: Option<&str>) -> String {
    if let Some(label) = custom.map(str::trim).filter(|s| !s.is_empty()) {
        return label.to_string();
    }
    server_url
        .strip_prefix("https://")
        .or_else(|| server_url.strip_prefix("http://"))
        .unwrap_or(server_url)
        .split('/')
        .next()
        .unwrap_or("Zammad")
        .to_string()
}

#[tauri::command]
pub async fn detect_system_proxy(server_url: String) -> Option<String> {
    let normalized = normalize_and_validate_server_url(&server_url).ok()?;
    detect_macos_proxy_for_url(&normalized)
}

#[tauri::command]
pub async fn list_profiles(app: AppHandle) -> Result<Vec<SavedProfileMetadata>, AppError> {
    keychain::list_profiles(&app)
}

#[tauri::command]
pub async fn test_connection(
    input: ConnectInput,
    state: State<'_, AppState>,
) -> Result<TestConnectionResult, AppError> {
    let server_url = normalize_and_validate_server_url(&input.server_url)?;
    let proxy_url = normalize_optional_proxy_url(input.proxy_url.as_deref())?;
    let secret = build_secret(&input)?;
    let start = Instant::now();

    let user = state
        .client
        .verify_agent(&server_url, proxy_url.as_deref(), &secret)
        .await?;
    let overviews_count = state
        .client
        .fetch_overviews(&server_url, proxy_url.as_deref(), &secret)
        .await
        .ok()
        .map(|items| items.len());

    Ok(TestConnectionResult {
        ok: true,
        server_url,
        user,
        overviews_count,
        latency_ms: start.elapsed().as_millis() as u64,
    })
}

#[tauri::command]
pub async fn connect_zammad(
    app: AppHandle,
    input: ConnectInput,
    state: State<'_, AppState>,
) -> Result<ConnectionSession, AppError> {
    let server_url = normalize_and_validate_server_url(&input.server_url)?;
    let proxy_url = normalize_optional_proxy_url(input.proxy_url.as_deref())?;
    let secret = build_secret(&input)?;
    let user = state
        .client
        .verify_agent(&server_url, proxy_url.as_deref(), &secret)
        .await?;
    let now = Utc::now().to_rfc3339();

    let profile_id = if input.remember_in_keychain {
        let login_hint = match &secret {
            AuthSecret::Token { .. } => Some(user.login.as_str()),
            AuthSecret::Basic { username, .. } => Some(username.as_str()),
        };
        let id = keychain::make_profile_id(&server_url, &input.auth_method, login_hint);
        keychain::store_secret(&id, &secret)?;

        let metadata = SavedProfileMetadata {
            id: id.clone(),
            label: default_label(&server_url, input.profile_label.as_deref()),
            server_url: server_url.clone(),
            proxy_url: proxy_url.clone(),
            auth_method: input.auth_method.clone(),
            username: Some(user.login.clone()),
            agent_name: user.display_name(),
            agent_email: user.email.clone(),
            last_connected_at: now.clone(),
        };
        keychain::upsert_profile(&app, metadata)?;
        Some(id)
    } else {
        None
    };

    let session = ConnectionSession {
        profile_id,
        server_url,
        proxy_url,
        auth_method: input.auth_method,
        saved_in_keychain: input.remember_in_keychain,
        user,
        connected_at: now,
    };

    let mut guard = state.active.lock().await;
    *guard = Some(ActiveRuntimeSession {
        session: session.clone(),
        secret,
    });

    Ok(session)
}

#[tauri::command]
pub async fn reconnect_profile(
    app: AppHandle,
    profile_id: String,
    state: State<'_, AppState>,
) -> Result<ConnectionSession, AppError> {
    let mut profile = keychain::get_profile(&app, &profile_id)?;
    let secret = keychain::load_secret(&profile_id)?;
    let user = state
        .client
        .verify_agent(&profile.server_url, profile.proxy_url.as_deref(), &secret)
        .await?;
    let now = Utc::now().to_rfc3339();

    profile.agent_name = user.display_name();
    profile.agent_email = user.email.clone();
    profile.username = Some(user.login.clone());
    profile.last_connected_at = now.clone();
    keychain::upsert_profile(&app, profile.clone())?;

    let session = ConnectionSession {
        profile_id: Some(profile.id),
        server_url: profile.server_url,
        proxy_url: profile.proxy_url,
        auth_method: profile.auth_method,
        saved_in_keychain: true,
        user,
        connected_at: now,
    };

    let mut guard = state.active.lock().await;
    *guard = Some(ActiveRuntimeSession {
        session: session.clone(),
        secret,
    });

    Ok(session)
}

#[tauri::command]
pub async fn delete_profile(
    app: AppHandle,
    profile_id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    keychain::delete_secret(&profile_id)?;
    keychain::remove_profile(&app, &profile_id)?;

    let mut guard = state.active.lock().await;
    if let Some(active) = guard.as_mut() {
        if active.session.profile_id.as_deref() == Some(profile_id.as_str()) {
            active.session.profile_id = None;
            active.session.saved_in_keychain = false;
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn logout_session(state: State<'_, AppState>) -> Result<(), AppError> {
    let mut guard = state.active.lock().await;
    *guard = None;
    Ok(())
}

#[tauri::command]
pub async fn get_active_session(
    state: State<'_, AppState>,
) -> Result<Option<ConnectionSession>, AppError> {
    let guard = state.active.lock().await;
    Ok(guard.as_ref().map(|entry| entry.session.clone()))
}

#[tauri::command]
pub async fn fetch_agent_overviews(
    state: State<'_, AppState>,
) -> Result<Vec<ZammadOverview>, AppError> {
    let (server_url, proxy_url, secret) = {
        let guard = state.active.lock().await;
        let active = guard.as_ref().ok_or(AppError::NotConnected)?;
        (
            active.session.server_url.clone(),
            active.session.proxy_url.clone(),
            active.secret.clone(),
        )
    };

    state
        .client
        .fetch_overviews(&server_url, proxy_url.as_deref(), &secret)
        .await
}
