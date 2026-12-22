//! Notes service - business logic for notes.

use crate::models::{Note, NoteTag, Tag, Uuid};
use crate::repositories::{notes as repo, tags as tag_repo};
use anyhow::Result;
use chrono::Utc;
use rusqlite::Connection;

pub fn create_note(conn: &Connection, title: String, content: String) -> Result<Note> {
    let now = Utc::now();
    let note = Note {
        id: Uuid::new_v4(),
        title,
        content,
        is_pinned: false,
        is_favourite: false,
        category_id: None,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };
    repo::create_note(conn, &note)?;
    Ok(note)
}

pub fn update_note(conn: &Connection, mut note: Note) -> Result<Note> {
    note.updated_at = Utc::now();
    repo::update_note(conn, &note)?;
    Ok(note)
}

pub fn toggle_pin(conn: &Connection, id: Uuid) -> Result<Note> {
    let mut note = repo::get_note(conn, id)?.ok_or_else(|| anyhow::anyhow!("Note not found"))?;
    note.is_pinned = !note.is_pinned;
    note.updated_at = Utc::now();
    repo::update_note(conn, &note)?;
    Ok(note)
}

pub fn toggle_favourite(conn: &Connection, id: Uuid) -> Result<Note> {
    let mut note = repo::get_note(conn, id)?.ok_or_else(|| anyhow::anyhow!("Note not found"))?;
    note.is_favourite = !note.is_favourite;
    note.updated_at = Utc::now();
    repo::update_note(conn, &note)?;
    Ok(note)
}

pub fn add_tag(conn: &Connection, note_id: Uuid, tag_name: &str) -> Result<()> {
    let tag = tag_repo::get_or_create_tag(conn, tag_name)?;
    repo::add_note_tag(conn, note_id, tag.id)?;
    Ok(())
}

pub fn remove_tag(conn: &Connection, note_id: Uuid, tag_id: Uuid) -> Result<()> {
    repo::remove_note_tag(conn, note_id, tag_id)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_notes_service() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();

        let note = create_note(&conn, "Title".into(), "Content".into()).unwrap();
        assert_eq!(note.title, "Title");

        let updated = update_note(&conn, Note { title: "New".into(), ..note.clone() }).unwrap();
        assert_eq!(updated.title, "New");

        let pinned = toggle_pin(&conn, note.id).unwrap();
        assert!(pinned.is_pinned);
    }
}