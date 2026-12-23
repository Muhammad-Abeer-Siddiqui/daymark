use std::fmt;
use std::io;

use serde::ser::{Serialize, Serializer};

#[derive(Debug)]
pub enum AppError {
    Database(rusqlite::Error),
    Io(io::Error),
    Path(String),
    DatabaseUnavailable(String),
    ConnectionLock,
    InvalidSchemaVersion(i64),
    UnsupportedSchema { found: u32, supported: u32 },
    Invalid(String),
    NotFound(&'static str),
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "database error: {error}"),
            Self::Io(error) => write!(formatter, "file system error: {error}"),
            Self::Path(error) => write!(formatter, "could not resolve app data directory: {error}"),
            Self::DatabaseUnavailable(error) => {
                write!(formatter, "database is unavailable: {error}")
            }
            Self::ConnectionLock => write!(formatter, "database connection lock is poisoned"),
            Self::InvalidSchemaVersion(version) => {
                write!(formatter, "invalid schema version in database: {version}")
            }
            Self::UnsupportedSchema { found, supported } => write!(
                formatter,
                "database schema version {found} is newer than this app supports ({supported})"
            ),
            Self::Invalid(message) => write!(formatter, "{message}"),
            Self::NotFound(what) => write!(formatter, "That {what} no longer exists."),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl AppError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
