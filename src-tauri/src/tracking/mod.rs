pub mod gym;
pub mod habits;
pub mod notes;
pub mod stats;
pub mod tasks;
pub mod water;

use crate::error::AppError;

/// Accepts a real calendar date written as YYYY-MM-DD.
fn check_day(day: &str) -> Result<(), AppError> {
    let error = || AppError::invalid("That date is not valid.");
    let bytes = day.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(error());
    }
    let number = |range: std::ops::Range<usize>| -> Result<u32, AppError> {
        let part = day.get(range).ok_or_else(error)?;
        if !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(error());
        }
        part.parse().map_err(|_| error())
    };
    let (year, month, date) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(error()),
    };
    if date == 0 || date > last {
        return Err(error());
    }
    Ok(())
}

fn clean_text<'a>(text: &'a str, what: &str, limit: usize) -> Result<&'a str, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::invalid(format!("Enter {what}.")));
    }
    if text.chars().count() > limit {
        return Err(AppError::invalid(format!(
            "Keep {what} under {limit} characters."
        )));
    }
    Ok(text)
}

/// Fails when a change matched no row.
fn expect_row(changed: usize, what: &'static str) -> Result<(), AppError> {
    if changed == 0 {
        return Err(AppError::NotFound(what));
    }
    Ok(())
}

/// Replaces SQLite's unique-constraint error with a readable message.
fn duplicate_as(error: rusqlite::Error, message: &str) -> AppError {
    match error.sqlite_error() {
        Some(inner) if inner.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE => {
            AppError::invalid(message)
        }
        _ => error.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::check_day;

    #[test]
    fn accepts_only_real_dates() {
        for day in ["2026-12-24", "2028-02-29", "2000-02-29"] {
            assert!(check_day(day).is_ok(), "{day}");
        }
        for day in [
            "",
            "2026-2-1",
            "2026-02-29",
            "1900-02-29",
            "2026-13-01",
            "2026-04-31",
            "2026-04-00",
            "20é6-04-1",
            "+026-04-01",
        ] {
            assert!(check_day(day).is_err(), "{day}");
        }
    }
}
