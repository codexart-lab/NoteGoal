//! Calendar service - aggregates activities for calendar view.

use crate::models::{Goal, HabitLog, Note, Reminder, Uuid};
use crate::repositories::{goals as goal_repo, habits as habit_repo, notes as note_repo, reminders as reminder_repo};
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::Connection;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct DayActivity {
    pub date: NaiveDate,
    pub notes: Vec<Note>,
    pub goal_deadlines: Vec<Goal>,
    pub habit_completions: Vec<HabitLog>,
    pub reminders: Vec<Reminder>,
}

pub fn get_month_activity(conn: &Connection, year: i32, month: u32) -> Result<HashMap<NaiveDate, DayActivity>> {
    let start = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let end = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let mut activities: HashMap<NaiveDate, DayActivity> = HashMap::new();

    // Notes created on each day
    let notes = note_repo::list_notes(conn)?;
    for note in notes {
        if !note.deleted_at.is_some() {
            let date = note.created_at.date_naive();
            if date >= start && date < end {
                activities.entry(date).or_default().notes.push(note);
            }
        }
    }

    // Goal deadlines
    let goals = goal_repo::list_goals(conn)?;
    for goal in goals {
        if goal.target_date >= start && goal.target_date < end {
            activities.entry(goal.target_date).or_default().goal_deadlines.push(goal);
        }
    }

    // Habit completions
    let mut stmt = conn.prepare(
        "SELECT hl.id, hl.habit_id, hl.completion_date, hl.completed
         FROM habit_logs hl
         JOIN habits h ON h.id = hl.habit_id
         WHERE hl.completed = 1 AND hl.completion_date >= ?1 AND hl.completion_date < ?2
         AND h.archived_at IS NULL",
    )?;
    let habit_logs = stmt.query_map([start.format("%Y-%m-%d").to_string(), end.format("%Y-%m-%d").to_string()], |row| {
        Ok(HabitLog {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            habit_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
            completion_date: NaiveDate::parse_from_str(&row.get::<_, String>(2)?, "%Y-%m-%d").unwrap(),
            completed: row.get::<_, i32>(3)? != 0,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    for log in habit_logs {
        activities.entry(log.completion_date).or_default().habit_completions.push(log);
    }

    // Reminders
    let reminders = reminder_repo::list_reminders(conn, true)?;
    for reminder in reminders {
        let date = reminder.scheduled_at.date_naive();
        if date >= start && date < end {
            activities.entry(date).or_default().reminders.push(reminder);
        }
    }

    Ok(activities)
}

pub fn get_day_activity(conn: &Connection, date: NaiveDate) -> Result<DayActivity> {
    let mut activity = DayActivity { date, ..Default::default() };

    // Notes
    let notes = note_repo::list_notes(conn)?;
    activity.notes = notes.into_iter()
        .filter(|n| n.created_at.date_naive() == date && n.deleted_at.is_none())
        .collect();

    // Goal deadlines
    let goals = goal_repo::list_goals(conn)?;
    activity.goal_deadlines = goals.into_iter()
        .filter(|g| g.target_date == date)
        .collect();

    // Habit completions
    let mut stmt = conn.prepare(
        "SELECT hl.id, hl.habit_id, hl.completion_date, hl.completed
         FROM habit_logs hl
         JOIN habits h ON h.id = hl.habit_id
         WHERE hl.completed = 1 AND hl.completion_date = ?1 AND h.archived_at IS NULL",
    )?;
    activity.habit_completions = stmt.query_map([date.format("%Y-%m-%d").to_string()], |row| {
        Ok(HabitLog {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            habit_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
            completion_date: NaiveDate::parse_from_str(&row.get::<_, String>(2)?, "%Y-%m-%d").unwrap(),
            completed: row.get::<_, i32>(3)? != 0,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    // Reminders
    let reminders = reminder_repo::list_reminders(conn, true)?;
    activity.reminders = reminders.into_iter()
        .filter(|r| r.scheduled_at.date_naive() == date)
        .collect();

    Ok(activity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_calendar_service() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let today = Utc::now().date_naive();

        let activity = get_day_activity(&conn, today).unwrap();
        assert_eq!(activity.date, today);
    }
}