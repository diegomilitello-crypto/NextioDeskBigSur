mod commands;
mod error;
mod keychain;
mod models;
mod zammad;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState::new().expect("impossibile inizializzare il client HTTP Zammad");

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::detect_system_proxy,
            commands::list_profiles,
            commands::test_connection,
            commands::connect_zammad,
            commands::reconnect_profile,
            commands::delete_profile,
            commands::logout_session,
            commands::get_active_session,
            commands::fetch_agent_overviews,
        ])
        .run(tauri::generate_context!())
        .expect("errore durante l'esecuzione di Nextio Desk");
}
