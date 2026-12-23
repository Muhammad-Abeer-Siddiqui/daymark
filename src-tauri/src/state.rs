use crate::database::Database;
use crate::error::AppError;

pub struct AppState {
    database: Option<Database>,
    startup_error: Option<String>,
}

impl AppState {
    pub fn new(database: Result<Database, AppError>) -> Self {
        match database {
            Ok(database) => Self {
                database: Some(database),
                startup_error: None,
            },
            Err(error) => Self {
                database: None,
                startup_error: Some(error.to_string()),
            },
        }
    }

    pub fn database(&self) -> Result<&Database, AppError> {
        self.database.as_ref().ok_or_else(|| {
            AppError::DatabaseUnavailable(
                self.startup_error
                    .clone()
                    .unwrap_or_else(|| "database was not initialized".to_owned()),
            )
        })
    }
}
