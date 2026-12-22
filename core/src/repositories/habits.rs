//! Habits repository.

use crate::models::{Habit, HabitFrequency, HabitLog, Uuid};
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};

impl Habit {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Habit {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            name: row.get(1)?,
            description: row.get(2)?,
            frequency: match row.get::<_, String>(3)?.as_str() {
                "daily" => HabitFrequency::Daily,
                "weekly" => HabitFrequency::Weekly,
                _ => HabitFrequency::Monthly,
            },
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                .unwrap()
                .with_timezone(&Utc),
            archived_at: row.get::<_, Option<String>>(5)?
                .map(|s| DateTime::parse_from_rfc3339(&s).unwrap().with_timezone(&Utc)),
        })
    }
}

impl HabitLog {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(HabitLog {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            habit_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
            completion_date: NaiveDate::parse_from_str(&row.get::<_, String>(2)?, "%Y-%m-%d").unwrap(),
            completed: row.get::<_, i32>(3)? != 0,
        })
    }
}

pub fn create_habit(conn: &Connection, habit: &Habit) -> Result<()> {
    conn.execute(
        "INSERT INTO habits (id, name, description, frequency, created_at, archived_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            habit.id.to_string(),
            habit.name,
            habit.description,
            format!("{:?}", habit.frequency).to_lowercase(),
            habit.created_at.to_rfc3339(),
            habit.archived_at.map(|d| d.to_rfc3339()),
        ],
    )?;
    Ok(())
}

pub fn list_habits(conn: &Connection, include_archived: bool) -> Result<Vec<Habit>> {
    let sql = if include_archived {
        "SELECT id, name, description, frequency, created_at, archived_at FROM habits ORDER BY created_at"
    } else {
        "SELECT id, name, description, frequency, created_at, archived_at FROM habits WHERE archived_at IS NULL ORDER BY created_at"
    };
    let mut stmt = conn.prepare(sql)?;
    let habits = stmt.query_map([], Habit::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(habits)
}

pub fn get_habit(conn: &Connection, id: Uuid) -> Result<Option<Habit>> {
    let habit = conn.query_row(
        "SELECT id, name, description, frequency, created_at, archived_at FROM habits WHERE id = ?1",
        [id.to_string()],
        Habit::from_row,
    ).optional()?;
    Ok(habit)
}

pub fn update_habit(conn: &Connection, habit: &Habit) -> Result<()> {
    conn.execute(
        "UPDATE habits SET name = ?1, description = ?2, frequency = ?3, archived_at = ?4 WHERE id = ?5",
        params![
            habit.name,
            habit.description,
            format!("{:?}", habit.frequency).to_lowercase(),
            habit.archived_at.map(|d| d.to_rfc3339()),
            habit.id.to_string(),
        ],
    )?;
    Ok(())
}

pub fn archive_habit(conn: &Connection, id: Uuid) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute("UPDATE habits SET archived_at = ?1 WHERE id = ?2", params![now, id.to_string()])?;
    Ok(())
}

/// Record a habit check-in (prevents duplicates via UNIQUE constraint)
pub fn check_in_habit(conn: &Connection, habit_id: Uuid, date: NaiveDate, completed: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO habit_logs (id, habit_id, completion_date, completed) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(habit_id, completion_date) DO UPDATE SET completed = ?4",
        params![
            Uuid::new_v4().to_string(),
            habit_id.to_string(),
            date.format("%Y-%m-%d").to_string(),
            completed as i32,
        ],
    )?;
    Ok(())
}

pub fn get_habit_log(conn: &Connection, habit_id: Uuid, date: NaiveDate) -> Result<Option<HabitLog>> {
    let log = conn.query_row(
        "SELECT id, habit_id, completion_date, completed FROM habit_logs WHERE habit_id = ?1 AND completion_date = ?2",
        params![habit_id.to_string(), date.format("%Y-%m-%d").to_string()],
        HabitLog::from_row,
    ).optional()?;
    Ok(log)
}

pub fn list_habit_logs(conn: &Connection, habit_id: Uuid) -> Result<Vec<HabitLog>> {
    let mut stmt = conn.prepare(
        "SELECT id, habit_id, completion_date, completed FROM habit_logs WHERE habit_id = ?1 ORDER BY completion_date DESC",
    )?;
    let logs = stmt.query_map([habit_id.to_string()], HabitLog::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(logs)
}

/// Calculate current streak for a habit
pub fn calculate_streak(conn: &Connection, habit_id: Uuid) -> Result<u32> {
    let mut stmt = conn.prepare(
        "SELECT completion_date FROM habit_logs WHERE habit_id = ?1 AND completed = 1 ORDER BY completion_date DESC",
    )?;
    let dates: Vec<NaiveDate> = stmt.query_map([habit_id.to_string()], |row| {
        Ok(NaiveDate::parse_from_str(&row.get::<_, String>(0)?, "%Y-%m-%d").unwrap())
    })?.collect::<Result<Vec<_>, _>>()?;

    if dates.is_empty() {
        return Ok(0);
    }

    let mut streak = 1;
    let mut expected = dates[0];
    for date in dates.iter().skip(1) {
        if *date == expected - chrono::Duration::days(1) {
            streak += 1;
            expected = *date;
        } else {
            break;
        }
    }
    Ok(streak)
}

/// Calculate longest streak
pub fn calculate_longest_streak(conn: &Connection, habit_id: Uuid) -> Result<u32> {
    let mut stmt = conn.prepare(
        "SELECT completion_date FROM habit_logs WHERE habit_id = ?1 AND completed = 1 ORDER BY completion_date",
    )?;
    let dates: Vec<NaiveDate> = stmt.query_map([habit_id.to_string()], |row| {
        Ok(NaiveDate::parse_from_str(&row.get::<_, String>(0)?, "%Y-%m-%d").unwrap())
    })?.collect::<Result<Vec<_>, _>>()?;

    if dates.is_empty() {
        return Ok(0);
    }

    let mut longest = 1;
    let mut current = 1;
    for i in 1..dates.len() {
        if dates[i] == dates[i - 1] + chrono::Duration::days(1) {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 1;
        }
    }
    Ok(longest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    #[test]
    fn test_habit_streak() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let habit_id = Uuid::new_v4();
        let now = Utc::now();

        create_habit(&conn, &Habit {
            id: habit_id,
            name: "Test Habit".into(),
            description: "".into(),
            frequency: HabitFrequency::Daily,
            created_at: now,
            archived_at: None,
        }).unwrap();

        // Check in for 3 consecutive days
        let today = now.date_naive();
        check_in_habit(&conn, habit_id, today, true).unwrap();
        check_in_habit(&conn, habit_id, today - chrono::Duration::days(1), true).unwrap();
        check_in_habit(&conn, habit_id, today - chrono::Duration::days(2), true).unwrap();

        let streak = calculate_streak(&conn, habit_id).unwrap();
        assert_eq!(streak, 3);

        // Miss a day
        check_in_habit(&conn, habit_id, today - chrono::Duration::days(4), false).unwrap();
        let streak = calculate_streak(&conn, habit_id).unwrap();
        assert_eq!(streak, 3); // Streak doesn't count missed day

        // Longest streak
        let longest = calculate_longest_streak(&conn, habit_id).unwrap();
        assert_eq!(longest, 3);
    }

    #[test]
    fn test_duplicate_checkin_prevented() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let habit_id = Uuid::new_v4();
        let now = Utc::now();

        create_habit(&conn, &Habit {
            id: habit_id,
            name: "Test".into(),
            description: "".into(),
            frequency: HabitFrequency::Daily,
            created_at: now,
            archived_at: None,
        }).unwrap();

        let today = now.date_naive();
        check_in_habit(&conn, habit_id, today, true).unwrap();
        check_in_habit(&conn, habit_id, today, true).unwrap(); // Should not fail, just update

        let logs = list_habit_logs(&conn, habit_id).unwrap();
        assert_eq!(logs.len(), 1);
    }
}