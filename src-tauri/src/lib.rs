mod application;
mod commands;
mod domain;
mod infrastructure;

use commands::{AppState, create_rule, delete_rule, get_connections, get_rules};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            get_connections,
            get_rules,
            create_rule,
            delete_rule,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
