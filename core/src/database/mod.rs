//! Database connection and migration management.

use anyhow::Result;
use rusqlite::Connection;

const MIGRATION_VERSION: i32 = 1;

/// Run all pending migrations.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    let current_version = get_version(conn)?;
    if current_version >= MIGRATION_VERSION {
        return Ok(());
    }

    let tx = conn.transaction()?;
    run_migrations(&tx)?;
    set_version(&tx, MIGRATION_VERSION)?;
    tx.commit()?;
    Ok(())
}

fn get_version(conn: &Connection) -> Result<i32> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;
    let version: i32 = conn
        .query_row("SELECT COALESCE(MAX(version), 0) FROM schema_version", [], |row| row.get(0))
        .unwrap_or(0);
    Ok(version)
}

fn set_version(conn: &Connection, version: i32) -> Result<()> {
    conn.execute(
        "INSERT INTO schema_version (version) VALUES (?1)",
        [version],
    )?;
    Ok(())
}

fn run_migrations(conn: &Connection) -> Result<()> {
    // Migration 1: Initial schema
    conn.execute_batch(include_str!("../../../migrations/001_initial.sql"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_migration_idempotent() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let mut conn = Connection::open(&db_path).unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap(); // Second run should not fail
        let version: i32 = conn
            .query_row("SELECT MAX(version) FROM schema_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, MIGRATION_VERSION);
    }
}