use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use super::{check_day, clean_text, duplicate_as, expect_row};
use crate::error::AppError;

const MUSCLE_GROUPS: &[&str] = &[
    "Chest",
    "Back",
    "Shoulders",
    "Biceps",
    "Triceps",
    "Forearms",
    "Legs",
    "Glutes",
    "Core",
    "Full body",
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GymDay {
    /// None until the question has been answered for this day.
    pub attended: Option<bool>,
    pub muscles: Vec<String>,
    pub sets: Vec<GymSet>,
    pub exercises: Vec<Exercise>,
    pub muscle_groups: &'static [&'static str],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GymSet {
    pub id: i64,
    pub exercise_id: i64,
    pub reps: i64,
    pub weight_kg: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exercise {
    pub id: i64,
    pub name: String,
    pub muscle_group: String,
    pub last_reps: Option<i64>,
    pub last_weight_kg: Option<f64>,
}

pub fn attended(connection: &Connection, day: &str) -> Result<Option<bool>, AppError> {
    check_day(day)?;
    Ok(connection
        .query_row(
            "SELECT attended FROM gym_days WHERE day = ?1",
            [day],
            |row| row.get(0),
        )
        .optional()?)
}

fn muscles(connection: &Connection, day: &str) -> Result<Vec<String>, AppError> {
    let mut muscles = connection
        .prepare("SELECT muscle_group FROM gym_day_muscles WHERE day = ?1")?
        .query_map([day], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    muscles.sort_by_key(|muscle| MUSCLE_GROUPS.iter().position(|group| group == muscle));
    Ok(muscles)
}

pub fn day(connection: &Connection, day: &str) -> Result<GymDay, AppError> {
    let attended = attended(connection, day)?;
    let sets = connection
        .prepare(
            "SELECT id, exercise_id, reps, weight_kg FROM gym_sets WHERE day = ?1 ORDER BY id",
        )?
        .query_map([day], |row| {
            Ok(GymSet {
                id: row.get(0)?,
                exercise_id: row.get(1)?,
                reps: row.get(2)?,
                weight_kg: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let exercises = connection
        .prepare(
            "SELECT e.id, e.name, e.muscle_group, s.reps, s.weight_kg
             FROM exercises e LEFT JOIN gym_sets s ON s.id = (
                 SELECT id FROM gym_sets WHERE exercise_id = e.id ORDER BY day DESC, id DESC LIMIT 1
             )
             ORDER BY e.name",
        )?
        .query_map([], |row| {
            Ok(Exercise {
                id: row.get(0)?,
                name: row.get(1)?,
                muscle_group: row.get(2)?,
                last_reps: row.get(3)?,
                last_weight_kg: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(GymDay {
        attended,
        muscles: muscles(connection, day)?,
        sets,
        exercises,
        muscle_groups: MUSCLE_GROUPS,
    })
}

pub fn set_attended(connection: &Connection, day: &str, attended: bool) -> Result<(), AppError> {
    check_day(day)?;
    let has_sets: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM gym_sets WHERE day = ?1)",
        [day],
        |row| row.get(0),
    )?;
    if !attended {
        if has_sets {
            return Err(AppError::invalid("Delete this day's sets first."));
        }
        connection.execute("DELETE FROM gym_day_muscles WHERE day = ?1", [day])?;
    }
    connection.execute(
        "INSERT INTO gym_days (day, attended) VALUES (?1, ?2)
         ON CONFLICT (day) DO UPDATE SET attended = excluded.attended",
        params![day, attended],
    )?;
    Ok(())
}

/// Replaces the day's muscle groups and marks the day as attended.
pub fn set_muscles(connection: &Connection, day: &str, groups: &[String]) -> Result<(), AppError> {
    set_attended(connection, day, true)?;
    if groups.is_empty() {
        return Err(AppError::invalid("Choose at least one muscle."));
    }
    for group in groups {
        if !MUSCLE_GROUPS.contains(&group.as_str()) {
            return Err(AppError::invalid("Choose a muscle group."));
        }
    }
    let used = connection
        .prepare(
            "SELECT DISTINCT e.muscle_group FROM gym_sets s
             JOIN exercises e ON e.id = s.exercise_id WHERE s.day = ?1",
        )?
        .query_map([day], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    if let Some(group) = used.iter().find(|group| !groups.contains(group)) {
        return Err(AppError::invalid(format!(
            "{group} has saved sets. Delete them before removing it."
        )));
    }
    connection.execute("DELETE FROM gym_day_muscles WHERE day = ?1", [day])?;
    for group in groups {
        connection.execute(
            "INSERT OR IGNORE INTO gym_day_muscles (day, muscle_group) VALUES (?1, ?2)",
            params![day, group],
        )?;
    }
    Ok(())
}

/// Creates an exercise, or updates the one with the given id. Returns its id.
pub fn save_exercise(
    connection: &Connection,
    id: Option<i64>,
    name: &str,
    muscle_group: &str,
) -> Result<i64, AppError> {
    let name = clean_text(name, "an exercise name", 60)?;
    if !MUSCLE_GROUPS.contains(&muscle_group) {
        return Err(AppError::invalid("Choose a muscle group."));
    }
    let duplicate = |error| duplicate_as(error, "You already have an exercise with that name.");
    if let Some(id) = id {
        let changed = connection
            .execute(
                "UPDATE exercises SET name = ?2, muscle_group = ?3 WHERE id = ?1",
                params![id, name, muscle_group],
            )
            .map_err(duplicate)?;
        expect_row(changed, "exercise")?;
        // Days that used this exercise must also list its new muscle group.
        connection.execute(
            "INSERT OR IGNORE INTO gym_day_muscles (day, muscle_group)
             SELECT DISTINCT day, ?2 FROM gym_sets WHERE exercise_id = ?1",
            params![id, muscle_group],
        )?;
        return Ok(id);
    }
    connection
        .execute(
            "INSERT INTO exercises (name, muscle_group) VALUES (?1, ?2)",
            params![name, muscle_group],
        )
        .map_err(duplicate)?;
    Ok(connection.last_insert_rowid())
}

pub fn delete_exercise(connection: &Connection, id: i64) -> Result<(), AppError> {
    let used: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM gym_sets WHERE exercise_id = ?1)",
        [id],
        |row| row.get(0),
    )?;
    if used {
        return Err(AppError::invalid(
            "This exercise has saved sets, so it can't be deleted.",
        ));
    }
    let changed = connection.execute("DELETE FROM exercises WHERE id = ?1", [id])?;
    expect_row(changed, "exercise")
}

/// Saves a set and marks the day as attended.
pub fn add_set(
    connection: &Connection,
    day: &str,
    exercise_id: i64,
    reps: i64,
    weight_kg: f64,
) -> Result<(), AppError> {
    check_day(day)?;
    if !(1..=1000).contains(&reps) {
        return Err(AppError::invalid("Enter reps from 1 to 1000."));
    }
    if !(0.0..=1000.0).contains(&weight_kg) {
        return Err(AppError::invalid("Enter a weight from 0 to 1000 kg."));
    }
    set_attended(connection, day, true)?;
    let changed = connection.execute(
        "INSERT INTO gym_sets (day, exercise_id, reps, weight_kg)
         SELECT ?1, id, ?3, ?4 FROM exercises WHERE id = ?2",
        params![day, exercise_id, reps, weight_kg],
    )?;
    expect_row(changed, "exercise")?;
    connection.execute(
        "INSERT OR IGNORE INTO gym_day_muscles (day, muscle_group)
         SELECT ?1, muscle_group FROM exercises WHERE id = ?2",
        params![day, exercise_id],
    )?;
    Ok(())
}

pub fn delete_set(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM gym_sets WHERE id = ?1", [id])?;
    expect_row(changed, "set")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    #[test]
    fn records_sets_and_attendance() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                let bench = save_exercise(connection, None, "Bench press", "Chest")?;
                assert!(save_exercise(connection, None, "bench PRESS", "Chest").is_err());
                assert!(save_exercise(connection, None, "Curl", "Elbow").is_err());

                add_set(connection, "2026-12-24", bench, 8, 62.5)?;
                add_set(connection, "2026-12-20", bench, 10, 50.0)?;
                assert!(add_set(connection, "2026-12-24", bench, 0, 10.0).is_err());
                assert!(add_set(connection, "2026-12-24", bench, 5, f64::NAN).is_err());
                assert!(add_set(connection, "2026-12-24", bench + 1, 5, 10.0).is_err());

                let gym = day(connection, "2026-12-24")?;
                assert_eq!(gym.attended, Some(true));
                assert_eq!(gym.muscles, ["Chest"]);
                assert_eq!(gym.sets.len(), 1);
                assert_eq!(gym.exercises[0].last_reps, Some(8));
                assert_eq!(gym.exercises[0].last_weight_kg, Some(62.5));

                assert!(set_attended(connection, "2026-12-24", false).is_err());
                assert!(delete_exercise(connection, bench).is_err());
                delete_set(connection, gym.sets[0].id)?;
                set_attended(connection, "2026-12-24", false)?;
                assert_eq!(attended(connection, "2026-12-24")?, Some(false));
                assert!(day(connection, "2026-12-24")?.muscles.is_empty());
                Ok(())
            })
            .expect("track gym");
    }

    #[test]
    fn keeps_muscles_that_have_sets() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                let choose = |groups: &[&str]| {
                    let groups: Vec<_> = groups.iter().map(|group| group.to_string()).collect();
                    set_muscles(connection, "2026-12-24", &groups)
                };
                assert_eq!(attended(connection, "2026-12-24")?, None);
                choose(&["Legs", "Chest"])?;
                let gym = day(connection, "2026-12-24")?;
                assert_eq!(gym.attended, Some(true));
                assert_eq!(gym.muscles, ["Chest", "Legs"]);

                let squat = save_exercise(connection, None, "Squat", "Legs")?;
                add_set(connection, "2026-12-24", squat, 8, 60.0)?;
                assert!(choose(&["Chest"]).is_err());
                assert!(choose(&[]).is_err());
                assert!(choose(&["Legs", "Elbow"]).is_err());
                choose(&["Legs"])?;
                assert_eq!(day(connection, "2026-12-24")?.muscles, ["Legs"]);

                save_exercise(connection, Some(squat), "Squat", "Glutes")?;
                assert_eq!(day(connection, "2026-12-24")?.muscles, ["Legs", "Glutes"]);
                Ok(())
            })
            .expect("choose muscles");
    }
}
