use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::Connection;
use rusqlite::backup::Backup;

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

    /// Runs one unit of work in a transaction. An error rolls everything back.
    pub fn transaction<T>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| AppError::ConnectionLock)?;
        let transaction = connection.transaction()?;
        let value = work(&transaction)?;
        transaction.commit()?;
        Ok(value)
    }

    /// Writes a consistent copy to a new file.
    pub fn copy_to(&self, path: &Path) -> Result<(), AppError> {
        let path = path
            .to_str()
            .ok_or_else(|| AppError::Path("the path is not valid text".to_owned()))?;
        self.connection
            .lock()
            .map_err(|_| AppError::ConnectionLock)?
            .execute("VACUUM INTO ?1", [path])?;
        Ok(())
    }

    /// Replaces everything with another database file. If it fails, nothing changes.
    pub fn replace_with(&self, path: &Path) -> Result<(), AppError> {
        // Opening it here also brings an older copy up to the current schema.
        let source = Self::open(path)?
            .connection
            .into_inner()
            .map_err(|_| AppError::ConnectionLock)?;
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| AppError::ConnectionLock)?;
        Backup::new(&source, &mut connection)?.run_to_completion(256, Duration::ZERO, None)?;
        Ok(())
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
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
    use crate::database::migrations::supported_version;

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
        assert_eq!(health.schema_version, supported_version());
        assert!(health.foreign_keys);

        let connection = database
            .connection
            .lock()
            .expect("lock in-memory connection");
        let (version, name): (u32, String) = connection
            .query_row(
                "SELECT version, name FROM schema_migrations ORDER BY version LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("read schema migration record");
        assert_eq!(version, 1);
        assert_eq!(name, "create_schema_migrations");

        let migration_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("count schema migrations");
        assert_eq!(migration_count, i64::from(supported_version()));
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
            assert_eq!(health.schema_version, supported_version());
            assert!(health.foreign_keys);
            assert_eq!(health.journal_mode, "wal");
        }

        assert!(path.is_file());

        {
            let database = Database::open(&path).expect("reopen file database");
            let health = database.health().expect("read reopened health check");
            assert_eq!(health.schema_version, supported_version());
            assert!(health.foreign_keys);
            assert_eq!(health.journal_mode, "wal");

            let connection = database.connection.lock().expect("lock reopened database");
            let migration_count: i64 = connection
                .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })
                .expect("count migrations after reopen");
            assert_eq!(migration_count, i64::from(supported_version()));
        }

        remove_temporary_database(&path);
    }

    #[test]
    fn upgrades_an_installed_phase_1_database() {
        let path = temporary_database_path("upgrade");
        rusqlite::Connection::open(&path)
            .expect("create old database")
            .execute_batch(
                "CREATE TABLE schema_migrations (
                     version INTEGER PRIMARY KEY NOT NULL,
                     name TEXT NOT NULL,
                     applied_at TEXT NOT NULL DEFAULT 'then'
                 );
                 INSERT INTO schema_migrations (version, name)
                 VALUES (1, 'create_schema_migrations');",
            )
            .expect("write phase 1 schema");

        let database = Database::open(&path).expect("upgrade database");
        assert_eq!(
            database.health().expect("health").schema_version,
            supported_version()
        );
        drop(database);
        remove_temporary_database(&path);
    }

    #[test]
    fn keeps_tracked_data_when_upgrading_from_version_2() {
        let path = temporary_database_path("upgrade-v2");
        let old = rusqlite::Connection::open(&path).expect("create old database");
        old.execute_batch(
            "CREATE TABLE schema_migrations (
                 version INTEGER PRIMARY KEY NOT NULL,
                 name TEXT NOT NULL,
                 applied_at TEXT NOT NULL DEFAULT 'then'
             );
             INSERT INTO schema_migrations (version, name) VALUES (1, 'one'), (2, 'two');",
        )
        .expect("write versions");
        old.execute_batch(include_str!("002_tracking.sql"))
            .expect("write version 2 schema");
        old.execute_batch(
            "INSERT INTO water_entries (amount_ml, occurred_at, day) VALUES (500, 1, '2026-12-24');
             INSERT INTO exercises (id, name, muscle_group) VALUES (1, 'Squat', 'Legs');
             INSERT INTO gym_days (day) VALUES ('2026-12-24');
             INSERT INTO gym_sets (day, exercise_id, reps, weight_kg)
             VALUES ('2026-12-24', 1, 8, 60);",
        )
        .expect("write tracked data");
        drop(old);

        let database = Database::open(&path).expect("upgrade database");
        database
            .transaction(|connection| {
                let water = crate::tracking::water::day(connection, "2026-12-24")?;
                assert_eq!(water.total_ml, 500);
                let gym = crate::tracking::gym::day(connection, "2026-12-24")?;
                assert_eq!(gym.attended, Some(true));
                assert_eq!(gym.muscles, ["Legs"]);
                assert_eq!(gym.sets.len(), 1);
                Ok(())
            })
            .expect("read upgraded data");
        drop(database);
        remove_temporary_database(&path);
    }

    #[test]
    fn rejects_a_database_from_a_newer_app() {
        let path = temporary_database_path("newer");
        drop(Database::open(&path).expect("create database"));
        rusqlite::Connection::open(&path)
            .expect("open database")
            .execute(
                "INSERT INTO schema_migrations (version, name) VALUES (999, 'future')",
                [],
            )
            .expect("add future version");

        assert!(Database::open(&path).is_err());
        remove_temporary_database(&path);
    }

    #[test]
    fn rolls_back_failed_work() {
        let database = Database::open_in_memory().expect("open database");
        let result: Result<(), _> = database.transaction(|connection| {
            connection.execute("INSERT INTO habits (name, created_at) VALUES ('x', 0)", [])?;
            Err(crate::error::AppError::NotFound("test"))
        });
        assert!(result.is_err());

        let count: i64 = database
            .transaction(|connection| {
                Ok(connection.query_row("SELECT COUNT(*) FROM habits", [], |row| row.get(0))?)
            })
            .expect("count habits");
        assert_eq!(count, 0);
    }
}
