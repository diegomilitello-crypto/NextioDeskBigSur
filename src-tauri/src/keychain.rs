use crate::error::AppError;
use crate::models::{AuthMethod, AuthSecret, SavedProfileMetadata};
use keyring::{Entry, Error as KeyringError};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const KEYCHAIN_SERVICE: &str = "it.nextiodesk.bigsur.zammad";
const PROFILES_FILE: &str = "profiles.json";

/// Builds a stable, ASCII-safe identifier for Keychain entries and profile storage.
pub fn make_profile_id(
    server_url: &str,
    auth_method: &AuthMethod,
    username: Option<&str>,
) -> String {
    let method_tag = match auth_method {
        AuthMethod::Token => "token",
        AuthMethod::Basic => "basic",
    };
    let identity = username.unwrap_or("api").trim().to_lowercase();
    let canonical = format!("{server_url}|{method_tag}|{identity}");
    let hash = fnv1a_64(canonical.as_bytes());
    let host_slug: String = server_url
        .strip_prefix("https://")
        .or_else(|| server_url.strip_prefix("http://"))
        .unwrap_or(server_url)
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .take(28)
        .collect();
    format!("{host_slug}-{method_tag}-{hash:016x}")
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn store_secret(profile_id: &str, secret: &AuthSecret) -> Result<(), AppError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, profile_id)
        .map_err(|e| AppError::Keychain(e.to_string()))?;
    let payload =
        serde_json::to_string(secret).map_err(|e| AppError::Storage(e.to_string()))?;
    entry
        .set_password(&payload)
        .map_err(|e| AppError::Keychain(e.to_string()))?;
    Ok(())
}

pub fn load_secret(profile_id: &str) -> Result<AuthSecret, AppError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, profile_id)
        .map_err(|e| AppError::Keychain(e.to_string()))?;
    let payload = entry.get_password().map_err(|e| match e {
        KeyringError::NoEntry => {
            AppError::KeychainNotFound("voce rimossa o non ancora salvata".into())
        }
        other => AppError::Keychain(other.to_string()),
    })?;
    serde_json::from_str(&payload).map_err(|e| AppError::Keychain(e.to_string()))
}

pub fn delete_secret(profile_id: &str) -> Result<(), AppError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, profile_id)
        .map_err(|e| AppError::Keychain(e.to_string()))?;
    match entry.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
        Err(other) => Err(AppError::Keychain(other.to_string())),
    }
}

fn profiles_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Storage(e.to_string()))?;
    fs::create_dir_all(&dir).map_err(|e| AppError::Storage(e.to_string()))?;
    Ok(dir.join(PROFILES_FILE))
}

pub fn read_profiles_from_path(path: &Path) -> Result<Vec<SavedProfileMetadata>, AppError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path).map_err(|e| AppError::Storage(e.to_string()))?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&raw).map_err(|e| AppError::Storage(e.to_string()))
}

pub fn write_profiles_to_path(
    path: &Path,
    profiles: &[SavedProfileMetadata],
) -> Result<(), AppError> {
    let serialized =
        serde_json::to_string_pretty(profiles).map_err(|e| AppError::Storage(e.to_string()))?;
    fs::write(path, serialized).map_err(|e| AppError::Storage(e.to_string()))?;
    Ok(())
}

pub fn list_profiles(app: &AppHandle) -> Result<Vec<SavedProfileMetadata>, AppError> {
    let path = profiles_path(app)?;
    let mut profiles = read_profiles_from_path(&path)?;
    profiles.sort_by(|a, b| b.last_connected_at.cmp(&a.last_connected_at));
    Ok(profiles)
}

pub fn upsert_profile(app: &AppHandle, profile: SavedProfileMetadata) -> Result<(), AppError> {
    let path = profiles_path(app)?;
    let mut profiles = read_profiles_from_path(&path)?;
    profiles.retain(|existing| existing.id != profile.id);
    profiles.insert(0, profile);
    write_profiles_to_path(&path, &profiles)
}

pub fn get_profile(app: &AppHandle, profile_id: &str) -> Result<SavedProfileMetadata, AppError> {
    let profiles = list_profiles(app)?;
    profiles
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| AppError::KeychainNotFound("profilo non trovato".into()))
}

pub fn remove_profile(app: &AppHandle, profile_id: &str) -> Result<(), AppError> {
    let path = profiles_path(app)?;
    let mut profiles = read_profiles_from_path(&path)?;
    profiles.retain(|p| p.id != profile_id);
    write_profiles_to_path(&path, &profiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_id_is_deterministic_and_distinct() {
        let a = make_profile_id("https://desk.example.com", &AuthMethod::Token, Some("agent@example.com"));
        let b = make_profile_id("https://desk.example.com", &AuthMethod::Token, Some("AGENT@example.com"));
        let c = make_profile_id("https://desk.example.com", &AuthMethod::Basic, Some("agent@example.com"));
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(a.is_ascii());
    }
}
