use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use super::{check_day, clean_text, duplicate_as, expect_row};
use crate::error::AppError;

const HISTORY_LIMIT: i64 = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    pub id: i64,
    pub name: String,
    pub day_count: i64,
    pub last_at: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitHistory {
    pub id: i64,
    pub name: String,
    pub total: i64,
    pub last_7_days: i64,
    pub last_30_days: i64,
    pub entries: Vec<HabitEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitEntry {
    pub id: i64,
    pub occurred_at: i64,
}

pub fn list(connection: &Connection, day: &str) -> Result<Vec<Habit>, AppError> {
    check_day(day)?;
    let habits = connection
        .prepare(
            "SELECT h.id, h.name, COUNT(e.id) FILTER (WHERE e.day = ?1), MAX(e.occurred_at)
             FROM habits h LEFT JOIN habit_entries e ON e.habit_id = h.id
             GROUP BY h.id ORDER BY h.id",
        )?
        .query_map([day], |row| {
            Ok(Habit {
                id: row.get(0)?,
                name: row.get(1)?,
                day_count: row.get(2)?,
                last_at: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(habits)
}

pub fn create(connection: &Connection, name: &str, at: i64) -> Result<(), AppError> {
    let name = clean_text(name, "a habit name", 60)?;
    connection
        .execute(
            "INSERT INTO habits (name, created_at) VALUES (?1, ?2)",
            params![name, at],
        )
        .map_err(|error| duplicate_as(error, "You already have a habit with that name."))?;
    Ok(())
}

pub fn rename(connection: &Connection, id: i64, name: &str) -> Result<(), AppError> {
    let name = clean_text(name, "a habit name", 60)?;
    let changed = connection
        .execute(
            "UPDATE habits SET name = ?2 WHERE id = ?1",
            params![id, name],
        )
        .map_err(|error| duplicate_as(error, "You already have a habit with that name."))?;
    expect_row(changed, "habit")
}

/// Deletes the habit and its whole history.
pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM habits WHERE id = ?1", [id])?;
    expect_row(changed, "habit")
}

pub fn log(connection: &Connection, habit_id: i64, day: &str, at: i64) -> Result<(), AppError> {
    check_day(day)?;
    let changed = connection.execute(
        "INSERT INTO habit_entries (habit_id, occurred_at, day)
         SELECT id, ?2, ?3 FROM habits WHERE id = ?1",
        params![habit_id, at, day],
    )?;
    expect_row(changed, "habit")
}

pub fn delete_entry(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM habit_entries WHERE id = ?1", [id])?;
    expect_row(changed, "habit entry")
}

pub fn history(connection: &Connection, id: i64, today: &str) -> Result<HabitHistory, AppError> {
    check_day(today)?;
    let name: Option<String> = connection
        .query_row("SELECT name FROM habits WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    let name = name.ok_or(AppError::NotFound("habit"))?;

    let (total, last_7_days, last_30_days) = connection.query_row(
        "SELECT COUNT(*),
                COUNT(*) FILTER (WHERE day BETWEEN date(?2, '-6 days') AND ?2),
                COUNT(*) FILTER (WHERE day BETWEEN date(?2, '-29 days') AND ?2)
         FROM habit_entries WHERE habit_id = ?1",
        params![id, today],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    let entries = connection
        .prepare(
            "SELECT id, occurred_at FROM habit_entries
             WHERE habit_id = ?1 ORDER BY occurred_at DESC, id DESC LIMIT ?2",
        )?
        .query_map([id, HISTORY_LIMIT], |row| {
            Ok(HabitEntry {
                id: row.get(0)?,
                occurred_at: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(HabitHistory {
        id,
        name,
        total,
        last_7_days,
        last_30_days,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    #[test]
    fn counts_entries_by_day_and_range() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                create(connection, "Reading", 0)?;
                assert!(create(connection, "reading", 0).is_err());
                let id = list(connection, "2026-12-24")?[0].id;

                log(connection, id, "2026-12-24", 400)?;
                log(connection, id, "2026-12-24", 500)?;
                log(connection, id, "2026-12-18", 300)?;
                log(connection, id, "2026-12-17", 200)?;
                log(connection, id, "2026-11-01", 100)?;
                assert!(log(connection, id + 1, "2026-12-24", 1).is_err());

                let habit = &list(connection, "2026-12-24")?[0];
                assert_eq!((habit.day_count, habit.last_at), (2, Some(500)));

                let summary = history(connection, id, "2026-12-24")?;
                assert_eq!(
                    (summary.total, summary.last_7_days, summary.last_30_days),
                    (5, 3, 4)
                );
                delete_entry(connection, summary.entries[0].id)?;
                assert_eq!(history(connection, id, "2026-12-24")?.total, 4);

                rename(connection, id, "Books")?;
                delete(connection, id)?;
                let left: i64 =
                    connection
                        .query_row("SELECT COUNT(*) FROM habit_entries", [], |row| row.get(0))?;
                assert_eq!(left, 0);
                Ok(())
            })
            .expect("track habits");
    }
}
