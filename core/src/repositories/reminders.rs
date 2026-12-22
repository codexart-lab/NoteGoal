//! Reminders repository.

use crate::models::{Recurrence, Reminder, Uuid};
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};

impl Reminder {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Reminder {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            title: row.get(1)?,
            description: row.get(2)?,
            scheduled_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                .unwrap()
                .with_timezone(&Utc),
            recurrence: match row.get::<_, String>(4)?.as_str() {
                "daily" => Recurrence::Daily,
                "weekly" => Recurrence::Weekly,
                _ => Recurrence::None,
            },
            is_enabled: row.get::<_, i32>(5)? != 0,
            notification_id: row.get(6)?,
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                .unwrap()
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                .unwrap()
                .with_timezone(&Utc),
        })
    }
}

pub fn create_reminder(conn: &Connection, reminder: &Reminder) -> Result<()> {
    conn.execute(
        "INSERT INTO reminders (id, title, description, scheduled_at, recurrence, is_enabled, notification_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            reminder.id.to_string(),
            reminder.title,
            reminder.description,
            reminder.scheduled_at.to_rfc3339(),
            format!("{:?}", reminder.recurrence).to_lowercase(),
            reminder.is_enabled as i32,
            reminder.notification_id,
            reminder.created_at.to_rfc3339(),
            reminder.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

pub fn list_reminders(conn: &Connection, enabled_only: bool) -> Result<Vec<Reminder>> {
    let sql = if enabled_only {
        "SELECT id, title, description, scheduled_at, recurrence, is_enabled, notification_id, created_at, updated_at
         FROM reminders WHERE is_enabled = 1 ORDER BY scheduled_at"
    } else {
        "SELECT id, title, description, scheduled_at, recurrence, is_enabled, notification_id, created_at, updated_at
         FROM reminders ORDER BY scheduled_at"
    };
    let mut stmt = conn.prepare(sql)?;
    let reminders = stmt.query_map([], Reminder::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(reminders)
}

pub fn get_reminder(conn: &Connection, id: Uuid) -> Result<Option<Reminder>> {
    let reminder = conn.query_row(
        "SELECT id, title, description, scheduled_at, recurrence, is_enabled, notification_id, created_at, updated_at
         FROM reminders WHERE id = ?1",
        [id.to_string()],
        Reminder::from_row,
    ).optional()?;
    Ok(reminder)
}

pub fn update_reminder(conn: &Connection, reminder: &Reminder) -> Result<()> {
    conn.execute(
        "UPDATE reminders SET title = ?1, description = ?2, scheduled_at = ?3, recurrence = ?4,
         is_enabled = ?5, notification_id = ?6, updated_at = ?7 WHERE id = ?8",
        params![
            reminder.title,
            reminder.description,
            reminder.scheduled_at.to_rfc3339(),
            format!("{:?}", reminder.recurrence).to_lowercase(),
            reminder.is_enabled as i32,
            reminder.notification_id,
            reminder.updated_at.to_rfc3339(),
            reminder.id.to_string(),
        ],
    )?;
    Ok(())
}

pub fn delete_reminder(conn: &Connection, id: Uuid) -> Result<()> {
    conn.execute("DELETE FROM reminders WHERE id = ?1", [id.to_string()])?;
    Ok(())
}

pub fn get_due_reminders(conn: &Connection, before: DateTime<Utc>) -> Result<Vec<Reminder>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, scheduled_at, recurrence, is_enabled, notification_id, created_at, updated_at
         FROM reminders WHERE is_enabled = 1 AND scheduled_at <= ?1 ORDER BY scheduled_at",
    )?;
    let reminders = stmt.query_map([before.to_rfc3339()], Reminder::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(reminders)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    #[test]
    fn test_reminders() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let id = Uuid::new_v4();
        let now = Utc::now();

        let reminder = Reminder {
            id,
            title: "Test Reminder".into(),
            description: "Desc".into(),
            scheduled_at: now + chrono::Duration::hours(1),
            recurrence: Recurrence::None,
            is_enabled: true,
            notification_id: Some(123),
            created_at: now,
            updated_at: now,
        };

        create_reminder(&conn, &reminder).unwrap();
        let fetched = get_reminder(&conn, id).unwrap().unwrap();
        assert_eq!(fetched.title, "Test Reminder");
        assert_eq!(fetched.notification_id, Some(123));
    }
}