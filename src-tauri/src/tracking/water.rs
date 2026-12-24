use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use super::{check_day, expect_row};
use crate::error::AppError;

const DEFAULT_GOAL_ML: i64 = 2500;
const GOAL_KEY: &str = "water_goal_ml";
const DEFAULT_GLASS_ML: i64 = 250;
const GLASS_KEY: &str = "water_glass_ml";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaterDay {
    pub glass_ml: i64,
    pub goal_ml: i64,
    pub total_ml: i64,
    pub entries: Vec<WaterEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaterEntry {
    pub id: i64,
    pub amount_ml: i64,
    pub occurred_at: i64,
}

pub fn day(connection: &Connection, day: &str) -> Result<WaterDay, AppError> {
    check_day(day)?;
    let entries = connection
        .prepare(
            "SELECT id, amount_ml, occurred_at FROM water_entries
             WHERE day = ?1 ORDER BY occurred_at DESC, id DESC",
        )?
        .query_map([day], |row| {
            Ok(WaterEntry {
                id: row.get(0)?,
                amount_ml: row.get(1)?,
                occurred_at: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(WaterDay {
        glass_ml: glass(connection)?,
        goal_ml: goal(connection)?,
        total_ml: entries.iter().map(|entry| entry.amount_ml).sum(),
        entries,
    })
}

pub fn add(connection: &Connection, day: &str, at: i64, amount_ml: i64) -> Result<(), AppError> {
    check_day(day)?;
    if !(1..=5000).contains(&amount_ml) {
        return Err(AppError::invalid("Enter an amount from 1 to 5000 ml."));
    }
    connection.execute(
        "INSERT INTO water_entries (amount_ml, occurred_at, day) VALUES (?1, ?2, ?3)",
        params![amount_ml, at, day],
    )?;
    Ok(())
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM water_entries WHERE id = ?1", [id])?;
    expect_row(changed, "water entry")
}

pub fn goal(connection: &Connection) -> Result<i64, AppError> {
    setting(connection, GOAL_KEY, DEFAULT_GOAL_ML)
}

pub fn glass(connection: &Connection) -> Result<i64, AppError> {
    setting(connection, GLASS_KEY, DEFAULT_GLASS_ML)
}

/// Entries stay in ml, so changing the glass size never changes how much was drunk.
pub fn set_glasses(
    connection: &Connection,
    goal_glasses: i64,
    glass_ml: i64,
) -> Result<(), AppError> {
    if !(1..=50).contains(&goal_glasses) {
        return Err(AppError::invalid("Enter a goal from 1 to 50 glasses."));
    }
    if !(50..=2000).contains(&glass_ml) {
        return Err(AppError::invalid("Enter a glass size from 50 to 2000 ml."));
    }
    save_setting(connection, GLASS_KEY, glass_ml)?;
    save_setting(connection, GOAL_KEY, goal_glasses * glass_ml)
}

fn setting(connection: &Connection, key: &str, default: i64) -> Result<i64, AppError> {
    let saved: Option<String> = connection
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(saved
        .and_then(|value| value.parse().ok())
        .unwrap_or(default))
}

fn save_setting(connection: &Connection, key: &str, value: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, value.to_string()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    #[test]
    fn totals_one_day_and_remembers_the_goal() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                add(connection, "2026-12-24", 1, 250)?;
                add(connection, "2026-12-24", 2, 500)?;
                add(connection, "2026-12-25", 3, 100)?;
                assert_eq!(day(connection, "2026-12-24")?.goal_ml, DEFAULT_GOAL_ML);
                set_glasses(connection, 10, 300)?;
                set_glasses(connection, 8, 400)?;
                assert!(set_glasses(connection, 0, 250).is_err());
                assert!(set_glasses(connection, 8, 0).is_err());

                let water = day(connection, "2026-12-24")?;
                assert_eq!(
                    (water.total_ml, water.goal_ml, water.glass_ml),
                    (750, 3200, 400)
                );

                delete(connection, water.entries[0].id)?;
                assert_eq!(day(connection, "2026-12-24")?.total_ml, 250);
                assert!(delete(connection, water.entries[0].id).is_err());
                assert!(add(connection, "2026-12-24", 1, 0).is_err());
                assert!(add(connection, "bad", 1, 100).is_err());
                Ok(())
            })
            .expect("track water");
    }
}
