//! Goals service - business logic for goals.

use crate::models::{Goal, GoalLog, GoalStatus, GoalType, Priority, Uuid};
use crate::repositories::goals as repo;
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::Connection;

pub fn create_goal(
    conn: &Connection,
    title: String,
    description: String,
    goal_type: GoalType,
    priority: Priority,
    start_date: NaiveDate,
    target_date: NaiveDate,
) -> Result<Goal> {
    let now = Utc::now();
    let goal = Goal {
        id: Uuid::new_v4(),
        title,
        description,
        goal_type,
        priority,
        start_date,
        target_date,
        status: GoalStatus::Pending,
        progress: 0,
        created_at: now,
        updated_at: now,
    };
    repo::create_goal(conn, &goal)?;
    Ok(goal)
}

pub fn update_goal(conn: &Connection, mut goal: Goal) -> Result<Goal> {
    goal.updated_at = Utc::now();
    repo::update_goal(conn, &goal)?;
    Ok(goal)
}

pub fn complete_goal(conn: &Connection, id: Uuid, progress: u8, notes: String) -> Result<Goal> {
    let mut goal = repo::get_goal(conn, id)?.ok_or_else(|| anyhow::anyhow!("Goal not found"))?;
    goal.status = if progress >= 100 { GoalStatus::Completed } else { GoalStatus::InProgress };
    goal.progress = progress;
    goal.updated_at = Utc::now();
    repo::update_goal(conn, &goal)?;

    let log = GoalLog {
        id: Uuid::new_v4(),
        goal_id: id,
        completion_date: Utc::now().date_naive(),
        progress,
        notes,
    };
    repo::create_goal_log(conn, &log)?;
    Ok(goal)
}

pub fn update_overdue_status(conn: &Connection) -> Result<()> {
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    conn.execute(
        "UPDATE goals SET status = 'overdue', updated_at = ?1 WHERE target_date < ?2 AND status IN ('pending', 'in_progress')",
        params![Utc::now().to_rfc3339(), today],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_goals_service() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let today = Utc::now().date_naive();

        let goal = create_goal(&conn, "Goal".into(), "Desc".into(), GoalType::Daily, Priority::High, today, today).unwrap();
        assert_eq!(goal.status, GoalStatus::Pending);

        let completed = complete_goal(&conn, goal.id, 100, "Done".into()).unwrap();
        assert_eq!(completed.status, GoalStatus::Completed);
        assert_eq!(completed.progress, 100);
    }
}