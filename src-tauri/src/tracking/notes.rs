use rusqlite::{Connection, params};
use serde::Serialize;

use super::{clean_text, expect_row};
use crate::error::AppError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: i64,
    pub body: String,
    pub updated_at: i64,
}

pub fn list(connection: &Connection) -> Result<Vec<Note>, AppError> {
    let notes = connection
        .prepare("SELECT id, body, updated_at FROM notes ORDER BY updated_at DESC, id DESC")?
        .query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                body: row.get(1)?,
                updated_at: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

/// Creates a note, or updates the one with the given id. Returns its id.
pub fn save(
    connection: &Connection,
    id: Option<i64>,
    body: &str,
    at: i64,
) -> Result<i64, AppError> {
    let body = clean_text(body, "a note", 20_000)?;
    if let Some(id) = id {
        let changed = connection.execute(
            "UPDATE notes SET body = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, body, at],
        )?;
        expect_row(changed, "note")?;
        return Ok(id);
    }
    connection.execute(
        "INSERT INTO notes (body, created_at, updated_at) VALUES (?1, ?2, ?2)",
        params![body, at],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM notes WHERE id = ?1", [id])?;
    expect_row(changed, "note")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    #[test]
    fn saves_edits_and_deletes_notes() {
        let database = Database::open_in_memory().expect("open database");
        database
            .transaction(|connection| {
                let first = save(connection, None, "First", 1)?;
                save(connection, None, "Second", 2)?;
                assert_eq!(save(connection, Some(first), "First, edited", 3)?, first);

                let notes = list(connection)?;
                assert_eq!(notes.len(), 2);
                assert_eq!(notes[0].body, "First, edited");

                delete(connection, first)?;
                assert!(save(connection, Some(first), "Gone", 4).is_err());
                assert_eq!(list(connection)?.len(), 1);
                Ok(())
            })
            .expect("track notes");
    }
}
