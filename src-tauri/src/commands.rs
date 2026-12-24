use std::io::{Read, Write};

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};

use crate::backup::{BackupStatus, BackupSummary, Backups};
use crate::database::data_directory;
use crate::error::AppError;
use crate::models::{APP_NAME, AppInfo, DatabaseHealth};
use crate::state::AppState;
use crate::tracking::{gym, habits, notes, stats, tasks, water};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Today {
    water: water::WaterDay,
    tasks: Vec<tasks::Task>,
    gym_attended: Option<bool>,
}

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

#[tauri::command]
pub fn today(state: State<'_, AppState>, day: String) -> Result<Today, AppError> {
    state.database()?.transaction(|c| {
        Ok(Today {
            water: water::day(c, &day)?,
            tasks: tasks::day(c, &day)?,
            gym_attended: gym::attended(c, &day)?,
        })
    })
}

#[tauri::command]
pub fn add_water(
    state: State<'_, AppState>,
    day: String,
    at: i64,
    amount_ml: i64,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| water::add(c, &day, at, amount_ml))
}

#[tauri::command]
pub fn delete_water(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database()?.transaction(|c| water::delete(c, id))
}

#[tauri::command]
pub fn set_glasses(
    state: State<'_, AppState>,
    goal_glasses: i64,
    glass_ml: i64,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| water::set_glasses(c, goal_glasses, glass_ml))
}

#[tauri::command]
pub fn add_task(state: State<'_, AppState>, day: String, title: String) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| tasks::add(c, &day, &title))
}

#[tauri::command]
pub fn set_task_done(
    state: State<'_, AppState>,
    id: i64,
    done_day: Option<String>,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| tasks::set_done(c, id, done_day.as_deref()))
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database()?.transaction(|c| tasks::delete(c, id))
}

#[tauri::command]
pub fn list_notes(state: State<'_, AppState>) -> Result<Vec<notes::Note>, AppError> {
    state.database()?.transaction(notes::list)
}

#[tauri::command]
pub fn save_note(
    state: State<'_, AppState>,
    id: Option<i64>,
    body: String,
    at: i64,
) -> Result<i64, AppError> {
    state
        .database()?
        .transaction(|c| notes::save(c, id, &body, at))
}

#[tauri::command]
pub fn delete_note(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database()?.transaction(|c| notes::delete(c, id))
}

#[tauri::command]
pub fn list_habits(
    state: State<'_, AppState>,
    day: String,
) -> Result<Vec<habits::Habit>, AppError> {
    state.database()?.transaction(|c| habits::list(c, &day))
}

#[tauri::command]
pub fn create_habit(state: State<'_, AppState>, name: String, at: i64) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| habits::create(c, &name, at))
}

#[tauri::command]
pub fn rename_habit(state: State<'_, AppState>, id: i64, name: String) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| habits::rename(c, id, &name))
}

#[tauri::command]
pub fn delete_habit(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database()?.transaction(|c| habits::delete(c, id))
}

#[tauri::command]
pub fn log_habit(
    state: State<'_, AppState>,
    id: i64,
    day: String,
    at: i64,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| habits::log(c, id, &day, at))
}

#[tauri::command]
pub fn delete_habit_entry(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| habits::delete_entry(c, id))
}

#[tauri::command]
pub fn habit_history(
    state: State<'_, AppState>,
    id: i64,
    today: String,
) -> Result<habits::HabitHistory, AppError> {
    state
        .database()?
        .transaction(|c| habits::history(c, id, &today))
}

#[tauri::command]
pub fn gym_day(state: State<'_, AppState>, day: String) -> Result<gym::GymDay, AppError> {
    state.database()?.transaction(|c| gym::day(c, &day))
}

#[tauri::command]
pub fn set_gym_attended(
    state: State<'_, AppState>,
    day: String,
    attended: bool,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| gym::set_attended(c, &day, attended))
}

#[tauri::command]
pub fn save_exercise(
    state: State<'_, AppState>,
    id: Option<i64>,
    name: String,
    muscle_group: String,
) -> Result<i64, AppError> {
    state
        .database()?
        .transaction(|c| gym::save_exercise(c, id, &name, &muscle_group))
}

#[tauri::command]
pub fn delete_exercise(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| gym::delete_exercise(c, id))
}

#[tauri::command]
pub fn add_set(
    state: State<'_, AppState>,
    day: String,
    exercise_id: i64,
    reps: i64,
    weight_kg: f64,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| gym::add_set(c, &day, exercise_id, reps, weight_kg))
}

#[tauri::command]
pub fn delete_set(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database()?.transaction(|c| gym::delete_set(c, id))
}

#[tauri::command]
pub fn stats(
    state: State<'_, AppState>,
    start: String,
    end: String,
    group: stats::GroupBy,
) -> Result<stats::Stats, AppError> {
    state
        .database()?
        .transaction(|c| stats::range(c, &start, &end, group))
}

#[tauri::command]
pub fn set_gym_muscles(
    state: State<'_, AppState>,
    day: String,
    groups: Vec<String>,
) -> Result<(), AppError> {
    state
        .database()?
        .transaction(|c| gym::set_muscles(c, &day, &groups))
}

/// Far larger than years of entries, but small enough to read into memory.
const MAX_BACKUP_BYTES: u64 = 100 * 1024 * 1024;

fn backups(app: &AppHandle) -> Result<Backups, AppError> {
    Ok(Backups::new(data_directory(app)?))
}

#[tauri::command]
pub fn backup_status(app: AppHandle, state: State<'_, AppState>) -> Result<BackupStatus, AppError> {
    backups(&app)?.status(state.database()?)
}

/// Asks where to save a backup. Returns false if the user cancels.
///
/// The commands that open a system dialog are async so they wait outside the main thread.
#[tauri::command]
pub async fn export_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: String,
    at: i64,
) -> Result<bool, AppError> {
    let database = state.database()?;
    let Some(target) = app
        .dialog()
        .file()
        .set_file_name(file_name)
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let backups = backups(&app)?;
    let bytes = backups.export(database)?;

    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut file = app.fs().open(target, options)?;
    file.write_all(&bytes)?;
    file.flush()?;
    backups.mark_exported(database, at)?;
    Ok(true)
}

/// Asks for a backup file and describes it. Returns nothing if the user cancels.
#[tauri::command]
pub async fn choose_backup(app: AppHandle) -> Result<Option<BackupSummary>, AppError> {
    let Some(source) = app.dialog().file().blocking_pick_file() else {
        return Ok(None);
    };
    let mut options = OpenOptions::new();
    options.read(true);
    let mut bytes = Vec::new();
    app.fs()
        .open(source, options)?
        .take(MAX_BACKUP_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BACKUP_BYTES {
        return Err(AppError::invalid("That file is too large to be a backup."));
    }
    backups(&app)?.prepare(&bytes).map(Some)
}

#[tauri::command]
pub fn restore_backup(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    backups(&app)?.restore(state.database()?)
}

#[tauri::command]
pub fn undo_import(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    backups(&app)?.undo(state.database()?)
}
