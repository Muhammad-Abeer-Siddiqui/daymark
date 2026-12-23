use rusqlite::{Connection, params};
use serde::Serialize;

use super::{check_day, clean_text, expect_row};
use crate::error::AppError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub day: String,
    pub done: bool,
}

/// Tasks planned for the day, plus earlier ones that were still open on it.
pub fn day(connection: &Connection, day: &str) -> Result<Vec<Task>, AppError> {
    check_day(day)?;
    let tasks = connection
        .prepare(
            "SELECT id, title, day, done_day IS NOT NULL AND done_day <= ?1 AS done FROM tasks
             WHERE day = ?1 OR (day < ?1 AND (done_day IS NULL OR done_day >= ?1))
             ORDER BY done, day, id",
        )?
        .query_map([day], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                day: row.get(2)?,
                done: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tasks)
}

pub fn add(connection: &Connection, day: &str, title: &str) -> Result<(), AppError> {
    check_day(day)?;
    let title = clean_text(title, "a task", 200)?;
    connection.execute(
        "INSERT INTO tasks (title, day) VALUES (?1, ?2)",
        params![title, day],
    )?;
    Ok(())
}

pub fn set_done(connection: &Connection, id: i64, done_day: Option<&str>) -> Result<(), AppError> {
    if let Some(day) = done_day {
        check_day(day)?;
    }
    let changed = connection.execute(
        "UPDATE tasks SET done_day = ?2 WHERE id = ?1",
        params![id, done_day],
    )?;
    expect_row(changed, "task")
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
    expect_row(changed, "task")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    #[test]
    fn carries_open_tasks_forward_until_done() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                add(connection, "2026-12-24", "  Buy protein ")?;
                assert!(add(connection, "2026-12-24", "   ").is_err());

                let carried = day(connection, "2026-12-26")?;
                assert_eq!(carried[0].title, "Buy protein");
                assert!(!carried[0].done);
                assert!(day(connection, "2026-12-23")?.is_empty());

                set_done(connection, carried[0].id, Some("2026-12-26"))?;
                assert!(day(connection, "2026-12-26")?[0].done);
                assert!(!day(connection, "2026-12-25")?[0].done);
                assert!(day(connection, "2026-12-27")?.is_empty());

                set_done(connection, carried[0].id, None)?;
                assert_eq!(day(connection, "2026-12-27")?.len(), 1);
                delete(connection, carried[0].id)?;
                assert!(day(connection, "2026-12-27")?.is_empty());
                Ok(())
            })
            .expect("track tasks");
    }
}
