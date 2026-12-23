use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::Connection;

use super::migrations;
use crate::error::AppError;
use crate::models::DatabaseHealth;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, AppError> {
        configure(&connection)?;
        migrations::migrate(&mut connection)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn health(&self) -> Result<DatabaseHealth, AppError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| AppError::ConnectionLock)?;

        let schema_version = migrations::current_version(&connection)?;
        let journal_mode: String =
            connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
        let foreign_keys: i64 =
            connection.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;

        Ok(DatabaseHealth {
            connected: true,
            schema_version,
            journal_mode: journal_mode.to_ascii_lowercase(),
            foreign_keys: foreign_keys != 0,
        })
    }

    #[cfg(test)]
    fn open_in_memory() -> Result<Self, AppError> {
        let connection = Connection::open_in_memory()?;
        Self::from_connection(connection)
    }
}

fn configure(connection: &Connection) -> Result<(), AppError> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    let _journal_mode: String =
        connection.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::Database;
    use crate::database::DATABASE_FILE_NAME;

    fn temporary_database_path(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before the Unix epoch")
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("daymark-{label}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&directory).expect("create temporary test directory");
        directory.join(DATABASE_FILE_NAME)
    }

    fn remove_temporary_database(path: &Path) {
        if let Some(directory) = path.parent() {
            let _ = fs::remove_dir_all(directory);
        }
    }

    #[test]
    fn initializes_schema_for_a_new_database() {
        let database = Database::open_in_memory().expect("open in-memory database");

        let health = database.health().expect("read database health");
        assert!(health.connected);
        assert_eq!(health.schema_version, 1);
        assert!(health.foreign_keys);

        let connection = database
            .connection
            .lock()
            .expect("lock in-memory connection");
        let (version, name): (u32, String) = connection
            .query_row("SELECT version, name FROM schema_migrations", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .expect("read schema migration record");
        assert_eq!(version, 1);
        assert_eq!(name, "create_schema_migrations");

        let migration_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("count schema migrations");
        assert_eq!(migration_count, 1);
    }

    #[test]
    fn enforces_foreign_keys_on_managed_connections() {
        let database = Database::open_in_memory().expect("open in-memory database");
        let connection = database.connection.lock().expect("lock connection");

        connection
            .execute_batch(
                "CREATE TABLE test_parent (id INTEGER PRIMARY KEY);
                 CREATE TABLE test_child (
                     parent_id INTEGER NOT NULL REFERENCES test_parent(id)
                 );",
            )
            .expect("create temporary test tables");

        let result = connection.execute("INSERT INTO test_child (parent_id) VALUES (99)", []);
        assert!(result.is_err());
    }

    #[test]
    fn persists_schema_and_settings_across_reopen() {
        let path = temporary_database_path("persistence");

        {
            let database = Database::open(&path).expect("create file database");
            let health = database.health().expect("read first health check");
            assert_eq!(health.schema_version, 1);
            assert!(health.foreign_keys);
            assert_eq!(health.journal_mode, "wal");
        }

        assert!(path.is_file());

        {
            let database = Database::open(&path).expect("reopen file database");
            let health = database.health().expect("read reopened health check");
            assert_eq!(health.schema_version, 1);
            assert!(health.foreign_keys);
            assert_eq!(health.journal_mode, "wal");

            let connection = database.connection.lock().expect("lock reopened database");
            let migration_count: i64 = connection
                .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })
                .expect("count migrations after reopen");
            assert_eq!(migration_count, 1);
        }

        remove_temporary_database(&path);
    }
}
