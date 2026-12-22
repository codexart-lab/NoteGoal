//! Search service - unified search across notes, goals, habits.

use crate::models::{Goal, Habit, Note, Uuid};
use crate::repositories::{notes as note_repo, goals as goal_repo, habits as habit_repo};
use anyhow::Result;
use rusqlite::Connection;

#[derive(Debug, Clone)]
pub enum SearchResult {
    Note(Note),
    Goal(Goal),
    Habit(Habit),
}

pub fn search_all(conn: &Connection, query: &str) -> Result<Vec<SearchResult>> {
    let mut results = Vec::new();

    // Search notes
    let notes = note_repo::search_notes(conn, query)?;
    for note in notes {
        results.push(SearchResult::Note(note));
    }

    // Search goals (simple LIKE search)
    let mut stmt = conn.prepare(
        "SELECT id, title, description, goal_type, priority, start_date, target_date, status, progress, created_at, updated_at
         FROM goals
         WHERE (title LIKE ?1 OR description LIKE ?1)
         ORDER BY target_date",
    )?;
    let goals = stmt.query_map([format!("%{}%", query)], |row| {
        Ok(Goal {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            title: row.get(1)?,
            description: row.get(2)?,
            goal_type: match row.get::<_, String>(3)?.as_str() {
                "daily" => crate::models::GoalType::Daily,
                "weekly" => crate::models::GoalType::Weekly,
                "monthly" => crate::models::GoalType::Monthly,
                _ => crate::models::GoalType::LongTerm,
            },
            priority: match row.get::<_, i32>(4)? {
                0 => crate::models::Priority::Low,
                1 => crate::models::Priority::Medium,
                _ => crate::models::Priority::High,
            },
            start_date: chrono::NaiveDate::parse_from_str(&row.get::<_, String>(5)?, "%Y-%m-%d").unwrap(),
            target_date: chrono::NaiveDate::parse_from_str(&row.get::<_, String>(6)?, "%Y-%m-%d").unwrap(),
            status: match row.get::<_, String>(7)?.as_str() {
                "pending" => crate::models::GoalStatus::Pending,
                "in_progress" => crate::models::GoalStatus::InProgress,
                "completed" => crate::models::GoalStatus::Completed,
                _ => crate::models::GoalStatus::Overdue,
            },
            progress: row.get(8)?,
            created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(9)?).unwrap().with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(10)?).unwrap().with_timezone(&chrono::Utc),
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    for goal in goals {
        results.push(SearchResult::Goal(goal));
    }

    // Search habits
    let mut stmt = conn.prepare(
        "SELECT id, name, description, frequency, created_at, archived_at
         FROM habits
         WHERE name LIKE ?1 OR description LIKE ?1
         ORDER BY created_at",
    )?;
    let habits = stmt.query_map([format!("%{}%", query)], |row| {
        Ok(Habit {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            name: row.get(1)?,
            description: row.get(2)?,
            frequency: match row.get::<_, String>(3)?.as_str() {
                "daily" => crate::models::HabitFrequency::Daily,
                "weekly" => crate::models::HabitFrequency::Weekly,
                _ => crate::models::HabitFrequency::Monthly,
            },
            created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?).unwrap().with_timezone(&chrono::Utc),
            archived_at: row.get::<_, Option<String>>(5)?
                .map(|s| chrono::DateTime::parse_from_rfc3339(&s).unwrap().with_timezone(&chrono::Utc)),
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    for habit in habits {
        results.push(SearchResult::Habit(habit));
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_search() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();

        let results = search_all(&conn, "test").unwrap();
        assert!(results.is_empty()); // Empty DB
    }
}