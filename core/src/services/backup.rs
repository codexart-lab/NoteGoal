//! Backup and restore service.

use crate::models::{BackupData, BackupSchema, Note, Category, Tag, NoteTag, Goal, GoalLog, Habit, HabitLog, Reminder, Setting, Uuid};
use crate::repositories::{notes as note_repo, categories as cat_repo, tags as tag_repo, goals as goal_repo, habits as habit_repo, reminders as reminder_repo, settings as settings_repo};
use anyhow::{Result, Context};
use chrono::Utc;
use rusqlite::Connection;
use serde_json;
use std::path::Path;

const BACKUP_VERSION: u32 = 1;

pub fn export_backup(conn: &Connection, app_version: &str) -> Result<BackupData> {
    let notes = note_repo::list_notes(conn)?;
    let categories = cat_repo::list_categories(conn)?;
    let tags = tag_repo::list_tags(conn)?;

    // Get note_tags
    let mut stmt = conn.prepare("SELECT note_id, tag_id FROM note_tags")?;
    let note_tags: Vec<NoteTag> = stmt.query_map([], |row| {
        Ok(NoteTag {
            note_id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            tag_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    let goals = goal_repo::list_goals(conn)?;
    let mut goal_logs = Vec::new();
    for goal in &goals {
        goal_logs.extend(goal_repo::list_goal_logs(conn, goal.id)?);
    }

    let habits = habit_repo::list_habits(conn, true)?;
    let mut habit_logs = Vec::new();
    for habit in &habits {
        habit_logs.extend(habit_repo::list_habit_logs(conn, habit.id)?);
    }

    let reminders = reminder_repo::list_reminders(conn, false)?;
    let settings = settings_repo::list_settings(conn)?;

    Ok(BackupData {
        schema: BackupSchema {
            version: BACKUP_VERSION,
            exported_at: Utc::now(),
            app_version: app_version.to_string(),
        },
        notes,
        categories,
        tags,
        note_tags,
        goals,
        goal_logs,
        habits,
        habit_logs,
        reminders,
        settings,
    })
}

pub fn export_backup_to_json(conn: &Connection, app_version: &str) -> Result<String> {
    let backup = export_backup(conn, app_version)?;
    let json = serde_json::to_string_pretty(&backup)?;
    Ok(json)
}

pub fn validate_backup(json: &str) -> Result<BackupData> {
    let backup: BackupData = serde_json::from_str(json)
        .context("Invalid JSON format")?;

    if backup.schema.version != BACKUP_VERSION {
        return Err(anyhow::anyhow!(
            "Unsupported backup version: {} (current: {})",
            backup.schema.version,
            BACKUP_VERSION
        ));
    }

    // Validate required fields
    if backup.notes.is_empty() && backup.categories.is_empty() && backup.goals.is_empty() {
        return Err(anyhow::anyhow!("Backup appears to be empty"));
    }

    Ok(backup)
}

pub fn import_backup(conn: &Connection, backup: BackupData) -> Result<ImportResult> {
    let mut result = ImportResult::default();
    let tx = conn.transaction()?;

    // Import categories first (referenced by notes)
    for cat in backup.categories {
        if let Err(e) = cat_repo::create_category(&tx, &cat) {
            result.errors.push(format!("Category {}: {}", cat.name, e));
        } else {
            result.categories_imported += 1;
        }
    }

    // Import tags
    for tag in backup.tags {
        if let Err(e) = tag_repo::create_tag(&tx, &tag) {
            result.errors.push(format!("Tag {}: {}", tag.name, e));
        } else {
            result.tags_imported += 1;
        }
    }

    // Import notes
    for note in backup.notes {
        if let Err(e) = note_repo::create_note(&tx, &note) {
            result.errors.push(format!("Note {}: {}", note.title, e));
        } else {
            result.notes_imported += 1;
        }
    }

    // Import note_tags
    for nt in backup.note_tags {
        if let Err(e) = note_repo::add_note_tag(&tx, nt.note_id, nt.tag_id) {
            result.errors.push(format!("NoteTag: {}", e));
        }
    }

    // Import goals
    for goal in backup.goals {
        if let Err(e) = goal_repo::create_goal(&tx, &goal) {
            result.errors.push(format!("Goal {}: {}", goal.title, e));
        } else {
            result.goals_imported += 1;
        }
    }

    // Import goal_logs
    for log in backup.goal_logs {
        if let Err(e) = goal_repo::create_goal_log(&tx, &log) {
            result.errors.push(format!("GoalLog: {}", e));
        }
    }

    // Import habits
    for habit in backup.habits {
        if let Err(e) = habit_repo::create_habit(&tx, &habit) {
            result.errors.push(format!("Habit {}: {}", habit.name, e));
        } else {
            result.habits_imported += 1;
        }
    }

    // Import habit_logs
    for log in backup.habit_logs {
        if let Err(e) = habit_repo::check_in_habit(&tx, log.habit_id, log.completion_date, log.completed) {
            result.errors.push(format!("HabitLog: {}", e));
        }
    }

    // Import reminders
    for reminder in backup.reminders {
        if let Err(e) = reminder_repo::create_reminder(&tx, &reminder) {
            result.errors.push(format!("Reminder {}: {}", reminder.title, e));
        } else {
            result.reminders_imported += 1;
        }
    }

    // Import settings
    for setting in backup.settings {
        if let Err(e) = settings_repo::set_setting(&tx, &setting.key, &setting.value) {
            result.errors.push(format!("Setting {}: {}", setting.key, e));
        }
    }

    tx.commit()?;
    Ok(result)
}

#[derive(Debug, Default)]
pub struct ImportResult {
    pub categories_imported: usize,
    pub tags_imported: usize,
    pub notes_imported: usize,
    pub goals_imported: usize,
    pub habits_imported: usize,
    pub reminders_imported: usize,
    pub errors: Vec<String>,
}

pub fn generate_backup_filename() -> String {
    let now = Utc::now();
    format!("NoteGoal_Backup_{}.json", now.format("%Y-%m-%d"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::open_database;
    use tempfile::tempdir;

    #[test]
    fn test_backup_export_import() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = open_database(&db_path).unwrap();

        let json = export_backup_to_json(&conn, "0.1.0").unwrap();
        let backup = validate_backup(&json).unwrap();
        assert_eq!(backup.schema.version, BACKUP_VERSION);

        // Import into new database
        let db_path2 = dir.path().join("test2.db");
        let conn2 = open_database(&db_path2).unwrap();
        let result = import_backup(&conn2, backup).unwrap();
        assert_eq!(result.categories_imported, 1); // Default "General"
    }
}