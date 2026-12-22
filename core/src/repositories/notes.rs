//! Notes repository.

use crate::models::{Note, NoteTag, Tag, Uuid};
use crate::repositories::with_transaction;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::path::Path;

impl Note {
    /// Convert from database row
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Note {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            title: row.get(1)?,
            content: row.get(2)?,
            is_pinned: row.get::<_, i32>(3)? != 0,
            is_favourite: row.get::<_, i32>(4)? != 0,
            category_id: row.get::<_, Option<String>>(5)?
                .map(|s| Uuid::parse_str(&s).unwrap()),
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                .unwrap()
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                .unwrap()
                .with_timezone(&Utc),
            deleted_at: row.get::<_, Option<String>>(8)?
                .map(|s| DateTime::parse_from_rfc3339(&s).unwrap().with_timezone(&Utc)),
        })
    }
}

/// Create a new note
pub fn create_note(conn: &Connection, note: &Note) -> Result<()> {
    conn.execute(
        "INSERT INTO notes (id, title, content, is_pinned, is_favourite, category_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            note.id.to_string(),
            note.title,
            note.content,
            note.is_pinned as i32,
            note.is_favourite as i32,
            note.category_id.map(|id| id.to_string()),
            note.created_at.to_rfc3339(),
            note.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

/// Get a note by ID (excluding soft-deleted)
pub fn get_note(conn: &Connection, id: Uuid) -> Result<Option<Note>> {
    let note = conn
        .query_row(
            "SELECT id, title, content, is_pinned, is_favourite, category_id, created_at, updated_at, deleted_at
             FROM notes WHERE id = ?1 AND deleted_at IS NULL",
            [id.to_string()],
            Note::from_row,
        )
        .optional()?;
    Ok(note)
}

/// Get all notes (excluding soft-deleted), ordered by pinned first, then updated_at desc
pub fn list_notes(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, is_pinned, is_favourite, category_id, created_at, updated_at, deleted_at
         FROM notes WHERE deleted_at IS NULL
         ORDER BY is_pinned DESC, updated_at DESC",
    )?;
    let notes = stmt.query_map([], Note::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

/// Update a note
pub fn update_note(conn: &Connection, note: &Note) -> Result<()> {
    conn.execute(
        "UPDATE notes SET title = ?1, content = ?2, is_pinned = ?3, is_favourite = ?4,
         category_id = ?5, updated_at = ?6 WHERE id = ?7 AND deleted_at IS NULL",
        params![
            note.title,
            note.content,
            note.is_pinned as i32,
            note.is_favourite as i32,
            note.category_id.map(|id| id.to_string()),
            note.updated_at.to_rfc3339(),
            note.id.to_string(),
        ],
    )?;
    Ok(())
}

/// Soft delete a note
pub fn delete_note(conn: &Connection, id: Uuid) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE notes SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
        params![now, id.to_string()],
    )?;
    Ok(())
}

/// Permanently delete a note (hard delete)
pub fn purge_note(conn: &Connection, id: Uuid) -> Result<()> {
    with_transaction(conn, |tx| {
        // Note: note_tags cascade via FK, FTS triggers handle notes_fts
        tx.execute("DELETE FROM notes WHERE id = ?1", [id.to_string()])?;
        Ok(())
    })
}

/// Restore a soft-deleted note
pub fn restore_note(conn: &Connection, id: Uuid) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE notes SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NOT NULL",
        params![now, id.to_string()],
    )?;
    Ok(())
}

/// Get recently deleted notes
pub fn list_deleted_notes(conn: &Connection, limit: usize) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, is_pinned, is_favourite, category_id, created_at, updated_at, deleted_at
         FROM notes WHERE deleted_at IS NOT NULL
         ORDER BY deleted_at DESC LIMIT ?1",
    )?;
    let notes = stmt.query_map([limit as i64], Note::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

/// Search notes using FTS5
pub fn search_notes(conn: &Connection, query: &str) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title, n.content, n.is_pinned, n.is_favourite, n.category_id, n.created_at, n.updated_at, n.deleted_at
         FROM notes_fts f
         JOIN notes n ON n.id = f.rowid
         WHERE notes_fts MATCH ?1 AND n.deleted_at IS NULL
         ORDER BY rank, n.is_pinned DESC, n.updated_at DESC",
    )?;
    let notes = stmt.query_map([query], Note::from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

/// Add tag to note
pub fn add_note_tag(conn: &Connection, note_id: Uuid, tag_id: Uuid) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
        params![note_id.to_string(), tag_id.to_string()],
    )?;
    Ok(())
}

/// Remove tag from note
pub fn remove_note_tag(conn: &Connection, note_id: Uuid, tag_id: Uuid) -> Result<()> {
    conn.execute(
        "DELETE FROM note_tags WHERE note_id = ?1 AND tag_id = ?2",
        params![note_id.to_string(), tag_id.to_string()],
    )?;
    Ok(())
}

/// Get tags for a note
pub fn get_note_tags(conn: &Connection, note_id: Uuid) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name FROM tags t
         JOIN note_tags nt ON nt.tag_id = t.id
         WHERE nt.note_id = ?1",
    )?;
    let tags = stmt
        .query_map([note_id.to_string()], |row| {
            Ok(Tag {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;
    use uuid::Uuid;

    fn setup() -> (tempfile::TempDir, Connection) {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();
        (dir, conn)
    }

    #[test]
    fn test_note_crud() {
        let (_dir, conn) = setup();
        let id = Uuid::new_v4();
        let now = Utc::now();

        let note = Note {
            id,
            title: "Test Note".into(),
            content: "Test content".into(),
            is_pinned: false,
            is_favourite: false,
            category_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_note(&conn, &note).unwrap();
        let fetched = get_note(&conn, id).unwrap().unwrap();
        assert_eq!(fetched.title, "Test Note");
        assert_eq!(fetched.content, "Test content");

        // Update
        let mut updated = fetched.clone();
        updated.title = "Updated".into();
        updated.updated_at = Utc::now();
        update_note(&conn, &updated).unwrap();
        let fetched = get_note(&conn, id).unwrap().unwrap();
        assert_eq!(fetched.title, "Updated");

        // Soft delete
        delete_note(&conn, id).unwrap();
        assert!(get_note(&conn, id).unwrap().is_none());

        // Restore
        restore_note(&conn, id).unwrap();
        assert!(get_note(&conn, id).unwrap().is_some());

        // Hard delete
        purge_note(&conn, id).unwrap();
        assert!(get_note(&conn, id).unwrap().is_none());
    }

    #[test]
    fn test_note_search() {
        let (_dir, conn) = setup();
        let now = Utc::now();

        for i in 1..=3 {
            create_note(&conn, &Note {
                id: Uuid::new_v4(),
                title: format!("Note {}", i),
                content: format!("Content about rust {}", i),
                is_pinned: false,
                is_favourite: false,
                category_id: None,
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }).unwrap();
        }

        let results = search_notes(&conn, "rust").unwrap();
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_note_tags() {
        let (_dir, conn) = setup();
        let note_id = Uuid::new_v4();
        let tag_id = Uuid::new_v4();
        let now = Utc::now();

        create_note(&conn, &Note {
            id: note_id,
            title: "Tagged".into(),
            content: "".into(),
            is_pinned: false,
            is_favourite: false,
            category_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }).unwrap();

        // Insert tag directly
        conn.execute("INSERT INTO tags (id, name) VALUES (?1, ?2)", [tag_id.to_string(), "test"]).unwrap();

        add_note_tag(&conn, note_id, tag_id).unwrap();
        let tags = get_note_tags(&conn, note_id).unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "test");

        remove_note_tag(&conn, note_id, tag_id).unwrap();
        let tags = get_note_tags(&conn, note_id).unwrap();
        assert_eq!(tags.len(), 0);
    }
}