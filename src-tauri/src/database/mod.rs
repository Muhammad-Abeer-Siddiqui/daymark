mod connection;
mod migrations;

use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::AppError;

pub use connection::Database;

pub const DATABASE_FILE_NAME: &str = "daymark.db";

/// Opens the database inside the app's private data directory.
///
/// On Android this is storage owned by the app's Linux user. Other apps and
/// the shared external storage cannot read it.
pub fn initialize(app: &AppHandle) -> Result<Database, AppError> {
    let data_directory = data_directory(app)?;
    fs::create_dir_all(&data_directory)?;
    Database::open(&data_directory.join(DATABASE_FILE_NAME))
}

pub fn data_directory(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_data_dir()
        .map_err(|error| AppError::Path(error.to_string()))
}
