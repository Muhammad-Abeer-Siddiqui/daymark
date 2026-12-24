mod commands;
mod database;
mod error;
mod models;
mod state;
mod tracking;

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
            commands::database_health,
            commands::today,
            commands::add_water,
            commands::delete_water,
            commands::set_glasses,
            commands::add_task,
            commands::set_task_done,
            commands::delete_task,
            commands::list_notes,
            commands::save_note,
            commands::delete_note,
            commands::list_habits,
            commands::create_habit,
            commands::rename_habit,
            commands::delete_habit,
            commands::log_habit,
            commands::delete_habit_entry,
            commands::habit_history,
            commands::gym_day,
            commands::set_gym_attended,
            commands::set_gym_muscles,
            commands::save_exercise,
            commands::delete_exercise,
            commands::add_set,
            commands::delete_set,
            commands::stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DAYMARK");
}
