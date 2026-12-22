//! NoteGoal Core Library
//! Pure Rust logic — no Slint, no Android dependencies.

pub mod database;
pub mod models;
pub mod repositories;
pub mod services;
pub mod notes;
pub mod goals;
pub mod habits;
pub mod calendar;
pub mod reminders;
pub mod backup;
pub mod search;

use anyhow::Result;
use std::path::Path;

/// Initialize the application database and run migrations.
pub fn initialize_database(db_path: &Path) -> Result<rusqlite::Connection> {
    let mut conn = rusqlite::Connection::open(db_path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    database::migrate(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_database_initialization() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = initialize_database(&db_path).unwrap();
        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(tables.contains(&"notes".to_string()));
        assert!(tables.contains(&"goals".to_string()));
        assert!(tables.contains(&"habits".to_string()));
    }
}