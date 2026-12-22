//! Goals repository.

use crate::models::{Goal, GoalLog, GoalStatus, GoalType, Priority, Uuid};
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};

impl Goal {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Goal {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            title: row.get(1)?,
            description: row.get(2)?,
            goal_type: match row.get::<_, String>(3)?.as_str() {
                "daily" => GoalType::Daily,
                "weekly" => GoalType::Weekly,
                "monthly" => GoalType::Monthly,
                _ => GoalType::LongTerm,
            },
            priority: match row.get::<_, i32>(4)? {
                0 => Priority::Low,
                1 => Priority::Medium,
                _ => Priority::High,
            },
            start_date: NaiveDate::parse_from_str(&row.get::<_, String>(5)?, "%Y-%m-%d").unwrap(),
            target_date: NaiveDate::parse_from_str(&row.get::<_, String>(6)?, "%Y-%m-%d").unwrap(),
            status: match row.get::<_, String>(7)?.as_str() {
                "pending" => GoalStatus::Pending,
                "in_progress" => GoalStatus::InProgress,
                "completed" => GoalStatus::Completed,
                _ => GoalStatus::Overdue,
            },
            progress: row.get::<_, u8>(8)?,
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(9)?)
                .unwrap()
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(10)?)
                .unwrap()
                .with_timezone(&Utc),
        })
    }
}

impl GoalLog {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(GoalLog {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            goal_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
            completion_date: NaiveDate::parse_from_str(&row.get::<_, String>(2)?, "%Y-%m-%d").unwrap(),
            progress: row.get(3)?,
            notes: row.get(4)?,
        })
    }
}

pub fn create_goal(conn: &Connection, goal: &Goal) -> Result<()> {
    conn.execute(
        "INSERT INTO goals (id, title, description, goal_type, priority, start_date, target_date, status, progress, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            goal.id.to_string(),
            goal.title,
            goal.description,
            format!("{:?}", goal.goal_type).to_lowercase(),
            goal.priority as i32,
            goal.start_date.format("%Y-%m-%d").to_string(),
            goal.target_date.format("%Y-%m-%d").to_string(),
            format!("{:?}", goal.status).to_lowercase(),
            goal.progress,
            goal.created_at.to_rfc3339(),
            goal.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

pub fn list_goals(conn: &Connection) -> Result<Vec<Goal>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, goal_type, priority, start_date, target_date, status, progress, created_at, updated_at
         FROM goals ORDER BY target_date, priority DESC",
    )?;
    let goals = stmt.query_map([], Goal::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(goals)
}

pub fn get_goal(conn: &Connection, id: Uuid) -> Result<Option<Goal>> {
    let goal = conn.query_row(
        "SELECT id, title, description, goal_type, priority, start_date, target_date, status, progress, created_at, updated_at
         FROM goals WHERE id = ?1",
        [id.to_string()],
        Goal::from_row,
    ).optional()?;
    Ok(goal)
}

pub fn update_goal(conn: &Connection, goal: &Goal) -> Result<()> {
    conn.execute(
        "UPDATE goals SET title = ?1, description = ?2, goal_type = ?3, priority = ?4,
         start_date = ?5, target_date = ?6, status = ?7, progress = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            goal.title,
            goal.description,
            format!("{:?}", goal.goal_type).to_lowercase(),
            goal.priority as i32,
            goal.start_date.format("%Y-%m-%d").to_string(),
            goal.target_date.format("%Y-%m-%d").to_string(),
            format!("{:?}", goal.status).to_lowercase(),
            goal.progress,
            goal.updated_at.to_rfc3339(),
            goal.id.to_string(),
        ],
    )?;
    Ok(())
}

pub fn delete_goal(conn: &Connection, id: Uuid) -> Result<()> {
    conn.execute("DELETE FROM goals WHERE id = ?1", [id.to_string()])?;
    Ok(())
}

pub fn create_goal_log(conn: &Connection, log: &GoalLog) -> Result<()> {
    conn.execute(
        "INSERT INTO goal_logs (id, goal_id, completion_date, progress, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            log.id.to_string(),
            log.goal_id.to_string(),
            log.completion_date.format("%Y-%m-%d").to_string(),
            log.progress,
            log.notes,
        ],
    )?;
    Ok(())
}

pub fn list_goal_logs(conn: &Connection, goal_id: Uuid) -> Result<Vec<GoalLog>> {
    let mut stmt = conn.prepare(
        "SELECT id, goal_id, completion_date, progress, notes FROM goal_logs WHERE goal_id = ?1 ORDER BY completion_date DESC",
    )?;
    let logs = stmt.query_map([goal_id.to_string()], GoalLog::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(logs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    #[test]
    fn test_goals() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let today = now.date_naive();

        let goal = Goal {
            id,
            title: "Test Goal".into(),
            description: "Desc".into(),
            goal_type: GoalType::Daily,
            priority: Priority::High,
            start_date: today,
            target_date: today,
            status: GoalStatus::Pending,
            progress: 0,
            created_at: now,
            updated_at: now,
        };

        create_goal(&conn, &goal).unwrap();
        let fetched = get_goal(&conn, id).unwrap().unwrap();
        assert_eq!(fetched.title, "Test Goal");
        assert_eq!(fetched.priority, Priority::High);
    }
}