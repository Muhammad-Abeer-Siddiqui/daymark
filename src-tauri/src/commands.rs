use tauri::State;

use crate::error::AppError;
use crate::models::{APP_NAME, AppInfo, DatabaseHealth};
use crate::state::AppState;

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: APP_NAME,
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
pub fn database_health(state: State<'_, AppState>) -> Result<DatabaseHealth, AppError> {
    state.database()?.health()
}
