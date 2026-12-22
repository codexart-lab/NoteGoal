//! Categories repository.

use crate::models::{Category, Uuid};
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};

impl Category {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Category {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            name: row.get(1)?,
            color: row.get(2)?,
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                .unwrap()
                .with_timezone(&Utc),
        })
    }
}

pub fn list_categories(conn: &Connection) -> Result<Vec<Category>> {
    let mut stmt = conn.prepare("SELECT id, name, color, created_at FROM categories ORDER BY name")?;
    let cats = stmt.query_map([], Category::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(cats)
}

pub fn create_category(conn: &Connection, cat: &Category) -> Result<()> {
    conn.execute(
        "INSERT INTO categories (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![cat.id.to_string(), cat.name, cat.color, cat.created_at.to_rfc3339()],
    )?;
    Ok(())
}

pub fn get_category(conn: &Connection, id: Uuid) -> Result<Option<Category>> {
    let cat = conn.query_row(
        "SELECT id, name, color, created_at FROM categories WHERE id = ?1",
        [id.to_string()],
        Category::from_row,
    ).optional()?;
    Ok(cat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    #[test]
    fn test_categories() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        let cats = list_categories(&conn).unwrap();
        assert_eq!(cats.len(), 1); // Default "General" category
        assert_eq!(cats[0].name, "General");
    }
}