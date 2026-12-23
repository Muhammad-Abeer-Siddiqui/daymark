mod commands;
mod database;
mod error;
mod models;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let database = database::initialize(app.handle());

            if let Err(error) = &database {
                eprintln!("DAYMARK: database initialization failed: {error}");
            }

            app.manage(AppState::new(database));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::database_health
        ])
        .run(tauri::generate_context!())
        .expect("error while running DAYMARK");
}
