//! Habits service - business logic for habits.

use crate::models::{Habit, HabitFrequency, HabitLog, Uuid};
use crate::repositories::habits as repo;
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::Connection;

pub fn create_habit(
    conn: &Connection,
    name: String,
    description: String,
    frequency: HabitFrequency,
) -> Result<Habit> {
    let now = Utc::now();
    let habit = Habit {
        id: Uuid::new_v4(),
        name,
        description,
        frequency,
        created_at: now,
        archived_at: None,
    };
    repo::create_habit(conn, &habit)?;
    Ok(habit)
}

pub fn update_habit(conn: &Connection, mut habit: Habit) -> Result<Habit> {
    repo::update_habit(conn, &habit)?;
    Ok(habit)
}

pub fn archive_habit(conn: &Connection, id: Uuid) -> Result<()> {
    repo::archive_habit(conn, id)?;
    Ok(())
}

pub fn check_in(conn: &Connection, habit_id: Uuid, date: NaiveDate, completed: bool) -> Result<HabitLog> {
    repo::check_in_habit(conn, habit_id, date, completed)?;
    let log = repo::get_habit_log(conn, habit_id, date)?.ok_or_else(|| anyhow::anyhow!("Log not created"))?;
    Ok(log)
}

pub fn get_stats(conn: &Connection, habit_id: Uuid) -> Result<HabitStats> {
    let current_streak = repo::calculate_streak(conn, habit_id)?;
    let longest_streak = repo::calculate_longest_streak(conn, habit_id)?;
    let logs = repo::list_habit_logs(conn, habit_id)?;
    let total_completed = logs.iter().filter(|l| l.completed).count() as u32;
    let total_days = logs.len() as u32;
    let completion_pct = if total_days > 0 { (total_completed * 100) / total_days } else { 0 };

    Ok(HabitStats {
        current_streak,
        longest_streak,
        total_completed,
        total_days,
        completion_percentage: completion_pct,
    })
}

#[derive(Debug, Clone)]
pub struct HabitStats {
    pub current_streak: u32,
    pub longest_streak: u32,
    pub total_completed: u32,
    pub total_days: u32,
    pub completion_percentage: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_habits_service() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let today = Utc::now().date_naive();

        let habit = create_habit(&conn, "Exercise".into(), "Daily workout".into(), HabitFrequency::Daily).unwrap();
        assert_eq!(habit.name, "Exercise");

        check_in(&conn, habit.id, today, true).unwrap();
        check_in(&conn, habit.id, today - chrono::Duration::days(1), true).unwrap();

        let stats = get_stats(&conn, habit.id).unwrap();
        assert_eq!(stats.current_streak, 2);
        assert_eq!(stats.completion_percentage, 100);
    }
}