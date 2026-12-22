//! Repository layer for database operations.

pub mod notes;
pub mod categories;
pub mod tags;
pub mod goals;
pub mod habits;
pub mod reminders;
pub mod settings;

use crate::database::migrate;
use anyhow::Result;
use rusqlite::Connection;
use std::path::Path;

/// Open a database connection with migrations applied.
pub fn open_database(db_path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(db_path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Transaction helper
pub fn with_transaction<F, T>(conn: &Connection, f: F) -> Result<T>
where
    F: FnOnce(&rusqlite::Transaction) -> Result<T>,
{
    let tx = conn.transaction()?;
    let result = f(&tx)?;
    tx.commit()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_open_database() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        // Foreign keys should be enabled
        let fk: i32 = conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0)).unwrap();
        assert_eq!(fk, 1);
    }
}