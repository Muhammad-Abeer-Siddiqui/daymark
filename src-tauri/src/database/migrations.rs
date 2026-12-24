use rusqlite::{Connection, TransactionBehavior, params};

use crate::error::AppError;

struct Migration {
    version: u32,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "create_schema_migrations",
        sql: "CREATE TABLE schema_migrations (
              version INTEGER PRIMARY KEY NOT NULL,
              name TEXT NOT NULL,
              applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
          );",
    },
    Migration {
        version: 2,
        name: "create_tracking_tables",
        sql: include_str!("002_tracking.sql"),
    },
    Migration {
        version: 3,
        name: "add_gym_answers",
        sql: include_str!("003_gym_answers.sql"),
    },
];

pub fn supported_version() -> u32 {
    MIGRATIONS.last().map_or(0, |migration| migration.version)
}

pub fn current_version(connection: &Connection) -> Result<u32, AppError> {
    let table_exists: bool = connection.query_row(
        "SELECT EXISTS(
             SELECT 1
             FROM sqlite_master
             WHERE type = 'table' AND name = 'schema_migrations'
         )",
        [],
        |row| row.get(0),
    )?;

    if !table_exists {
        return Ok(0);
    }

    let version: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;

    u32::try_from(version).map_err(|_| AppError::InvalidSchemaVersion(version))
}

pub fn migrate(connection: &mut Connection) -> Result<(), AppError> {
    let version = current_version(connection)?;
    let supported = supported_version();

    if version > supported {
        return Err(AppError::UnsupportedSchema {
            found: version,
            supported,
        });
    }

    for migration in MIGRATIONS {
        if migration.version <= version {
            continue;
        }

        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(migration.sql)?;
        transaction.execute(
            "INSERT INTO schema_migrations (version, name) VALUES (?1, ?2)",
            params![migration.version, migration.name],
        )?;
        transaction.commit()?;
    }

    Ok(())
}
