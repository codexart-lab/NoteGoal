//! Reminders service - business logic for reminders.

use crate::models::{Recurrence, Reminder, Uuid};
use crate::repositories::reminders as repo;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::Connection;

pub fn create_reminder(
    conn: &Connection,
    title: String,
    description: String,
    scheduled_at: DateTime<Utc>,
    recurrence: Recurrence,
) -> Result<Reminder> {
    let now = Utc::now();
    let reminder = Reminder {
        id: Uuid::new_v4(),
        title,
        description,
        scheduled_at,
        recurrence,
        is_enabled: true,
        notification_id: None,
        created_at: now,
        updated_at: now,
    };
    repo::create_reminder(conn, &reminder)?;
    Ok(reminder)
}

pub fn update_reminder(conn: &Connection, mut reminder: Reminder) -> Result<Reminder> {
    reminder.updated_at = Utc::now();
    repo::update_reminder(conn, &reminder)?;
    Ok(reminder)
}

pub fn toggle_reminder(conn: &Connection, id: Uuid) -> Result<Reminder> {
    let mut reminder = repo::get_reminder(conn, id)?.ok_or_else(|| anyhow::anyhow!("Reminder not found"))?;
    reminder.is_enabled = !reminder.is_enabled;
    reminder.updated_at = Utc::now();
    repo::update_reminder(conn, &reminder)?;
    Ok(reminder)
}

pub fn get_due_reminders(conn: &Connection) -> Result<Vec<Reminder>> {
    repo::get_due_reminders(conn, Utc::now())
}

/// Called after a reminder fires to reschedule recurring reminders
pub fn process_fired_reminder(conn: &Connection, mut reminder: Reminder) -> Result<Option<Reminder>> {
    match reminder.recurrence {
        Recurrence::None => {
            reminder.is_enabled = false;
            reminder.updated_at = Utc::now();
            repo::update_reminder(conn, &reminder)?;
            Ok(None)
        }
        Recurrence::Daily => {
            reminder.scheduled_at = reminder.scheduled_at + chrono::Duration::days(1);
            reminder.updated_at = Utc::now();
            repo::update_reminder(conn, &reminder)?;
            Ok(Some(reminder))
        }
        Recurrence::Weekly => {
            reminder.scheduled_at = reminder.scheduled_at + chrono::Duration::weeks(1);
            reminder.updated_at = Utc::now();
            repo::update_reminder(conn, &reminder)?;
            Ok(Some(reminder))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_reminders_service() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let now = Utc::now();

        let reminder = create_reminder(&conn, "Test".into(), "Desc".into(), now + chrono::Duration::hours(1), Recurrence::Daily).unwrap();
        assert!(reminder.is_enabled);

        let toggled = toggle_reminder(&conn, reminder.id).unwrap();
        assert!(!toggled.is_enabled);
    }
}