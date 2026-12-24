use rusqlite::{Connection, ToSql, params};
use serde::{Deserialize, Serialize};

use super::{check_day, water};
use crate::error::AppError;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupBy {
    Day,
    Month,
}

impl GroupBy {
    /// How much of a YYYY-MM-DD date identifies its group.
    fn key_length(self) -> i64 {
        match self {
            Self::Day => 10,
            Self::Month => 7,
        }
    }
}

/// One value per day or month. Groups without entries are left out.
#[derive(Debug, PartialEq, Serialize)]
pub struct Point {
    pub key: String,
    pub value: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub water_goal_ml: i64,
    pub water_glass_ml: i64,
    pub water_ml: Vec<Point>,
    /// Days with any water logged.
    pub water_days: i64,
    pub water_goal_days: i64,
    pub gym_days: Vec<Point>,
    pub gym_sets: Vec<Point>,
    pub gym_volume_kg: Vec<Point>,
    pub muscle_group_sets: Vec<Point>,
    pub tasks_done: Vec<Point>,
    pub habits: Vec<HabitStats>,
}

#[derive(Debug, Serialize)]
pub struct HabitStats {
    pub name: String,
    pub points: Vec<Point>,
}

pub fn range(
    connection: &Connection,
    start: &str,
    end: &str,
    group: GroupBy,
) -> Result<Stats, AppError> {
    check_day(start)?;
    check_day(end)?;
    if start > end {
        return Err(AppError::invalid("The start date is after the end date."));
    }

    let length = group.key_length();
    let base = params![start, end, length];
    let water_goal_ml = water::goal(connection)?;
    let (water_days, water_goal_days) = connection.query_row(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE total >= ?3) FROM (
             SELECT SUM(amount_ml) AS total FROM water_entries
             WHERE day BETWEEN ?1 AND ?2 GROUP BY day
         )",
        params![start, end, water_goal_ml],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let habits = connection
        .prepare("SELECT id, name FROM habits ORDER BY id")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<(i64, String)>, _>>()?
        .into_iter()
        .map(|(id, name)| {
            let points = points(
                connection,
                "SELECT substr(day, 1, ?3), COUNT(*) FROM habit_entries
                 WHERE day BETWEEN ?1 AND ?2 AND habit_id = ?4 GROUP BY 1 ORDER BY 1",
                params![start, end, length, id],
            )?;
            Ok(HabitStats { name, points })
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    Ok(Stats {
        water_goal_ml,
        water_glass_ml: water::glass(connection)?,
        water_days,
        water_goal_days,
        water_ml: points(
            connection,
            "SELECT substr(day, 1, ?3), SUM(amount_ml) FROM water_entries
             WHERE day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 1",
            base,
        )?,
        gym_days: points(
            connection,
            "SELECT substr(day, 1, ?3), COUNT(*) FROM gym_days
             WHERE attended = 1 AND day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 1",
            base,
        )?,
        gym_sets: points(
            connection,
            "SELECT substr(day, 1, ?3), COUNT(*) FROM gym_sets
             WHERE day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 1",
            base,
        )?,
        gym_volume_kg: points(
            connection,
            "SELECT substr(day, 1, ?3), SUM(reps * weight_kg) FROM gym_sets
             WHERE day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 1",
            base,
        )?,
        muscle_group_sets: points(
            connection,
            "SELECT e.muscle_group, COUNT(*) FROM gym_sets s
             JOIN exercises e ON e.id = s.exercise_id
             WHERE s.day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 2 DESC, 1",
            params![start, end],
        )?,
        tasks_done: points(
            connection,
            "SELECT substr(done_day, 1, ?3), COUNT(*) FROM tasks
             WHERE done_day BETWEEN ?1 AND ?2 GROUP BY 1 ORDER BY 1",
            base,
        )?,
        habits,
    })
}

fn points(
    connection: &Connection,
    sql: &str,
    params: &[&dyn ToSql],
) -> Result<Vec<Point>, AppError> {
    let points = connection
        .prepare(sql)?
        .query_map(params, |row| {
            Ok(Point {
                key: row.get(0)?,
                value: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use crate::tracking::{gym, habits, tasks};

    fn point(key: &str, value: f64) -> Point {
        Point {
            key: key.to_owned(),
            value,
        }
    }

    #[test]
    fn groups_by_day_and_month_inside_the_range() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                water::add(connection, "2026-11-30", 1, 1000)?;
                water::add(connection, "2026-12-01", 2, 2000)?;
                water::add(connection, "2026-12-01", 3, 600)?;
                water::add(connection, "2026-12-02", 4, 500)?;
                let squat = gym::save_exercise(connection, None, "Squat", "Legs")?;
                gym::add_set(connection, "2026-12-01", squat, 10, 60.5)?;
                gym::add_set(connection, "2026-12-01", squat, 5, 80.0)?;
                gym::set_attended(connection, "2026-12-02", true)?;
                gym::set_attended(connection, "2026-12-03", false)?;
                habits::create(connection, "Reading", 0)?;
                let habit = habits::list(connection, "2026-12-01")?[0].id;
                habits::log(connection, habit, "2026-12-02", 1)?;
                tasks::add(connection, "2026-12-01", "Task")?;
                let task = tasks::day(connection, "2026-12-01")?[0].id;
                tasks::set_done(connection, task, Some("2026-12-02"))?;

                let month = range(connection, "2026-12-01", "2026-12-31", GroupBy::Day)?;
                assert_eq!(
                    month.water_ml,
                    [point("2026-12-01", 2600.0), point("2026-12-02", 500.0)]
                );
                assert_eq!((month.water_days, month.water_goal_days), (2, 1));
                assert_eq!(month.gym_days.len(), 2);
                assert_eq!(month.gym_volume_kg, [point("2026-12-01", 1005.0)]);
                assert_eq!(month.muscle_group_sets, [point("Legs", 2.0)]);
                assert_eq!(month.tasks_done, [point("2026-12-02", 1.0)]);
                assert_eq!(month.habits[0].points, [point("2026-12-02", 1.0)]);

                let year = range(connection, "2026-01-01", "2026-12-31", GroupBy::Month)?;
                assert_eq!(
                    year.water_ml,
                    [point("2026-11", 1000.0), point("2026-12", 3100.0)]
                );
                assert_eq!(year.gym_days, [point("2026-12", 2.0)]);
                assert!(range(connection, "2026-12-02", "2026-12-01", GroupBy::Day).is_err());
                Ok(())
            })
            .expect("compute stats");
    }
}
