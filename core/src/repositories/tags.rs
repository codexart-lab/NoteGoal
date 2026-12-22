//! Tags repository.

use crate::models::{Tag, Uuid};
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension, Row};

impl Tag {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Tag {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            name: row.get(1)?,
        })
    }
}

pub fn list_tags(conn: &Connection) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name")?;
    let tags = stmt.query_map([], Tag::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(tags)
}

pub fn create_tag(conn: &Connection, tag: &Tag) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO tags (id, name) VALUES (?1, ?2)",
        params![tag.id.to_string(), tag.name],
    )?;
    Ok(())
}

pub fn get_or_create_tag(conn: &Connection, name: &str) -> Result<Tag> {
    if let Some(tag) = conn
        .query_row("SELECT id, name FROM tags WHERE name = ?1", [name], Tag::from_row)
        .optional()?
    {
        return Ok(tag);
    }
    let tag = Tag { id: Uuid::new_v4(), name: name.to_string() };
    create_tag(conn, &tag)?;
    Ok(tag)
}

pub fn delete_tag(conn: &Connection, id: Uuid) -> Result<()> {
    conn.execute("DELETE FROM tags WHERE id = ?1", [id.to_string()])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    #[test]
    fn test_tags() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        
        let tag = get_or_create_tag(&conn, "rust").unwrap();
        assert_eq!(tag.name, "rust");
        
        let tag2 = get_or_create_tag(&conn, "rust").unwrap();
        assert_eq!(tag.id, tag2.id); // Same tag returned
    }
}