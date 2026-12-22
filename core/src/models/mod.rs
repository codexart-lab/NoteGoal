//! Data models for NoteGoal.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Note model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub is_pinned: bool,
    pub is_favourite: bool,
    pub category_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Category model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub created_at: DateTime<Utc>,
}

/// Tag model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
}

/// Goal model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub goal_type: GoalType,
    pub priority: Priority,
    pub start_date: NaiveDate,
    pub target_date: NaiveDate,
    pub status: GoalStatus,
    pub progress: u8, // 0-100
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalType {
    Daily,
    Weekly,
    Monthly,
    LongTerm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Pending,
    InProgress,
    Completed,
    Overdue,
}

/// GoalLog model (completion history)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalLog {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub completion_date: NaiveDate,
    pub progress: u8,
    pub notes: String,
}

/// Habit model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Habit {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub frequency: HabitFrequency,
    pub created_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HabitFrequency {
    Daily,
    Weekly,
    Monthly,
}

/// HabitLog model (daily check-in)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitLog {
    pub id: Uuid,
    pub habit_id: Uuid,
    pub completion_date: NaiveDate,
    pub completed: bool,
}

/// Reminder model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub scheduled_at: DateTime<Utc>,
    pub recurrence: Recurrence,
    pub is_enabled: bool,
    pub notification_id: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recurrence {
    None,
    Daily,
    Weekly,
}

/// Settings model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
    pub updated_at: DateTime<Utc>,
}

/// Backup schema version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSchema {
    pub version: u32,
    pub exported_at: DateTime<Utc>,
    pub app_version: String,
}

/// Backup data container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupData {
    pub schema: BackupSchema,
    pub notes: Vec<Note>,
    pub categories: Vec<Category>,
    pub tags: Vec<Tag>,
    pub note_tags: Vec<NoteTag>,
    pub goals: Vec<Goal>,
    pub goal_logs: Vec<GoalLog>,
    pub habits: Vec<Habit>,
    pub habit_logs: Vec<HabitLog>,
    pub reminders: Vec<Reminder>,
    pub settings: Vec<Setting>,
}

/// Note-Tag join for backup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteTag {
    pub note_id: Uuid,
    pub tag_id: Uuid,
}

// Helper trait for converting between DB rows and models
pub trait FromRow: Sized {
    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self>;
}