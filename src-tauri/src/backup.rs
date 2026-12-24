//! Backup files are complete copies of the SQLite database. Older ones are upgraded by the
//! same migrations as the app's own database.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;

use crate::database::Database;
use crate::error::AppError;

const EXPORT_FILE: &str = "export.db";
const IMPORT_FILE: &str = "import.db";
const UNDO_FILE: &str = "before-import.db";
const LAST_BACKUP_KEY: &str = "last_backup_at";
const NOT_A_BACKUP: &str = "That file is not a DAYMARK backup.";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    pub last_backup_at: Option<i64>,
    pub can_undo_import: bool,
}

/// What a chosen backup contains, shown before anything is replaced.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    pub last_day: Option<String>,
    pub water_entries: i64,
    pub gym_days: i64,
    pub gym_sets: i64,
    pub tasks: i64,
    pub habits: i64,
    pub habit_entries: i64,
    pub notes: i64,
}

/// Works with files in the app's private data directory.
pub struct Backups {
    directory: PathBuf,
}

impl Backups {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.directory.join(name)
    }

    pub fn status(&self, database: &Database) -> Result<BackupStatus, AppError> {
        let saved: Option<String> = database.transaction(|connection| {
            Ok(connection
                .query_row(
                    "SELECT value FROM settings WHERE key = ?1",
                    [LAST_BACKUP_KEY],
                    |row| row.get(0),
                )
                .optional()?)
        })?;
        Ok(BackupStatus {
            last_backup_at: saved.and_then(|value| value.parse().ok()),
            can_undo_import: self.path(UNDO_FILE).exists(),
        })
    }

    /// The bytes of a consistent copy of the database.
    pub fn export(&self, database: &Database) -> Result<Vec<u8>, AppError> {
        let path = self.path(EXPORT_FILE);
        remove(&path)?;
        database.copy_to(&path)?;
        let bytes = fs::read(&path);
        remove(&path)?;
        Ok(bytes?)
    }

    pub fn mark_exported(&self, database: &Database, at: i64) -> Result<(), AppError> {
        database.transaction(|connection| {
            connection.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                (LAST_BACKUP_KEY, at.to_string()),
            )?;
            Ok(())
        })
    }

    /// Checks a backup and keeps it ready for `restore`. The app's data is not touched.
    pub fn prepare(&self, bytes: &[u8]) -> Result<BackupSummary, AppError> {
        let path = self.path(IMPORT_FILE);
        remove(&path)?;
        fs::write(&path, bytes)?;
        let summary = check(&path).and_then(|()| summarize(&path));
        if summary.is_err() {
            remove(&path)?;
        }
        summary
    }

    /// Replaces all data with the prepared backup, keeping a copy for `undo`.
    pub fn restore(&self, database: &Database) -> Result<(), AppError> {
        let import = self.path(IMPORT_FILE);
        if !import.exists() {
            return Err(AppError::invalid("Choose a backup file first."));
        }
        let undo = self.path(UNDO_FILE);
        remove(&undo)?;
        database.copy_to(&undo)?;
        database.replace_with(&import)?;
        remove(&import)
    }

    /// Goes back to the data from before the last import.
    pub fn undo(&self, database: &Database) -> Result<(), AppError> {
        let undo = self.path(UNDO_FILE);
        if !undo.exists() {
            return Err(AppError::invalid("There is no import to undo."));
        }
        database.replace_with(&undo)?;
        remove(&undo)
    }
}

/// Deletes a database file and its journal files, if they exist.
fn remove(path: &Path) -> Result<(), AppError> {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        match fs::remove_file(PathBuf::from(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
    }
    Ok(())
}

/// Rejects other files, damaged backups, and anything the app would not create itself.
fn check(path: &Path) -> Result<(), AppError> {
    let not_a_backup = |_| AppError::invalid(NOT_A_BACKUP);
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(not_a_backup)?;
    let (tables, others): (i64, i64) = connection
        .query_row(
            "SELECT COUNT(*) FILTER (WHERE type = 'table' AND name IN
                        ('schema_migrations', 'settings', 'water_entries', 'tasks', 'notes',
                         'habits', 'habit_entries', 'exercises', 'gym_days', 'gym_sets')),
                    COUNT(*) FILTER (WHERE type IN ('trigger', 'view'))
             FROM sqlite_master",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(not_a_backup)?;
    if tables != 10 || others != 0 {
        return Err(AppError::invalid(NOT_A_BACKUP));
    }

    let damaged = || AppError::invalid("This backup file is damaged.");
    let integrity: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|_| damaged())?;
    let broken_links = connection
        .prepare("PRAGMA foreign_key_check")?
        .exists([])
        .map_err(|_| damaged())?;
    if integrity != "ok" || broken_links {
        return Err(damaged());
    }
    Ok(())
}

/// Upgrades the prepared copy to the current schema and counts what is in it.
fn summarize(path: &Path) -> Result<BackupSummary, AppError> {
    let database = Database::open(path).map_err(|error| match error {
        AppError::UnsupportedSchema { .. } => AppError::invalid(
            "This backup was made by a newer version of DAYMARK. Update the app first.",
        ),
        other => other,
    })?;
    database.transaction(|connection| {
        Ok(connection.query_row(
            "SELECT (SELECT MAX(day) FROM (
                         SELECT day FROM water_entries UNION ALL
                         SELECT day FROM gym_days UNION ALL
                         SELECT day FROM habit_entries UNION ALL
                         SELECT done_day FROM tasks)),
                    (SELECT COUNT(*) FROM water_entries),
                    (SELECT COUNT(*) FROM gym_days WHERE attended = 1),
                    (SELECT COUNT(*) FROM gym_sets),
                    (SELECT COUNT(*) FROM tasks),
                    (SELECT COUNT(*) FROM habits),
                    (SELECT COUNT(*) FROM habit_entries),
                    (SELECT COUNT(*) FROM notes)",
            [],
            |row| {
                Ok(BackupSummary {
                    last_day: row.get(0)?,
                    water_entries: row.get(1)?,
                    gym_days: row.get(2)?,
                    gym_sets: row.get(3)?,
                    tasks: row.get(4)?,
                    habits: row.get(5)?,
                    habit_entries: row.get(6)?,
                    notes: row.get(7)?,
                })
            },
        )?)
    })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::tracking::{gym, notes, water};

    const DAY: &str = "2026-12-24";

    fn with_backups(label: &str, test: impl FnOnce(&Backups, &Database)) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("read clock")
            .as_nanos();
        let directory = std::env::temp_dir().join(format!("daymark-backup-{label}-{nonce}"));
        fs::create_dir_all(&directory).expect("create directory");
        let database = Database::open(&directory.join("daymark.db")).expect("open database");
        test(&Backups::new(directory.clone()), &database);
        drop(database);
        fs::remove_dir_all(directory).expect("remove directory");
    }

    fn add_water(database: &Database, times: usize) {
        database
            .transaction(|connection| {
                (0..times).try_for_each(|_| water::add(connection, DAY, 1, 250))
            })
            .expect("add water");
    }

    fn total(database: &Database) -> i64 {
        database
            .transaction(|connection| Ok(water::day(connection, DAY)?.total_ml))
            .expect("read water")
    }

    #[test]
    fn restores_a_backup_and_can_undo_it() {
        with_backups("restore", |backups, database| {
            add_water(database, 2);
            database
                .transaction(|connection| {
                    let squat = gym::save_exercise(connection, None, "Squat", "Legs")?;
                    gym::add_set(connection, DAY, squat, 8, 60.0)?;
                    notes::save(connection, None, "Note", 1)?;
                    Ok(())
                })
                .expect("add data");
            let bytes = backups.export(database).expect("export");
            add_water(database, 3);

            let summary = backups.prepare(&bytes).expect("prepare");
            assert_eq!(
                summary,
                BackupSummary {
                    last_day: Some(DAY.to_owned()),
                    water_entries: 2,
                    gym_days: 1,
                    gym_sets: 1,
                    tasks: 0,
                    habits: 0,
                    habit_entries: 0,
                    notes: 1,
                }
            );
            assert_eq!(total(database), 1250, "choosing a file changes nothing");

            backups.restore(database).expect("restore");
            assert_eq!(total(database), 500);
            assert!(backups.restore(database).is_err());
            add_water(database, 1);
            assert_eq!(total(database), 750, "the database still works");

            assert!(backups.status(database).expect("status").can_undo_import);
            backups.undo(database).expect("undo");
            assert_eq!(total(database), 1250);
            assert!(backups.undo(database).is_err());
        });
    }

    #[test]
    fn a_restored_backup_survives_reopening() {
        with_backups("reopen", |backups, database| {
            add_water(database, 1);
            let bytes = backups.export(database).expect("export");
            add_water(database, 1);
            backups.prepare(&bytes).expect("prepare");
            backups.restore(database).expect("restore");

            let reopened = Database::open(&backups.path("daymark.db")).expect("reopen");
            assert_eq!(total(&reopened), 250);
            let health = reopened.health().expect("health");
            assert!(health.foreign_keys);
            assert_eq!(health.journal_mode, "wal");
        });
    }

    #[test]
    fn rejects_other_files_without_touching_data() {
        with_backups("reject", |backups, database| {
            add_water(database, 1);
            let good = backups.export(database).expect("export");

            let other = backups.path("other.db");
            Connection::open(&other)
                .expect("create")
                .execute_batch("CREATE TABLE t (x);")
                .expect("write");
            let newer = backups.path("newer.db");
            fs::write(&newer, &good).expect("write");
            Connection::open(&newer)
                .expect("open")
                .execute_batch("INSERT INTO schema_migrations (version, name) VALUES (999, 'x');")
                .expect("write");
            let trigger = backups.path("trigger.db");
            fs::write(&trigger, &good).expect("write");
            Connection::open(&trigger)
                .expect("open")
                .execute_batch(
                    "CREATE TRIGGER t AFTER INSERT ON notes BEGIN DELETE FROM notes; END;",
                )
                .expect("write");

            let read = |path: &Path| fs::read(path).expect("read");
            for bytes in [
                Vec::new(),
                b"just some text".to_vec(),
                read(&other),
                read(&newer),
                read(&trigger),
                good[..good.len() / 2].to_vec(),
            ] {
                assert!(backups.prepare(&bytes).is_err());
                assert!(backups.restore(database).is_err());
            }
            assert_eq!(total(database), 250);
        });
    }

    #[test]
    fn remembers_the_last_backup() {
        with_backups("status", |backups, database| {
            let status = backups.status(database).expect("status");
            assert_eq!(status.last_backup_at, None);
            assert!(!status.can_undo_import);
            backups.mark_exported(database, 123).expect("mark");
            backups.mark_exported(database, 456).expect("mark");
            let status = backups.status(database).expect("status");
            assert_eq!(status.last_backup_at, Some(456));
        });
    }
}
