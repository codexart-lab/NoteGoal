-- NoteGoal Database Schema v1
-- Created: 2024

-- Enable foreign keys
PRAGMA foreign_keys = ON;

-- ============================================
-- NOTES
-- ============================================
CREATE TABLE notes (
    id TEXT PRIMARY KEY,                    -- UUID v4
    title TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL DEFAULT '',
    is_pinned INTEGER NOT NULL DEFAULT 0,   -- 0 = false, 1 = true
    is_favourite INTEGER NOT NULL DEFAULT 0,
    category_id TEXT,
    created_at TEXT NOT NULL,               -- ISO8601 UTC
    updated_at TEXT NOT NULL,               -- ISO8601 UTC
    deleted_at TEXT,                        -- NULL = not deleted, ISO8601 UTC when deleted
    FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL
);

CREATE INDEX idx_notes_category ON notes(category_id);
CREATE INDEX idx_notes_created ON notes(created_at);
CREATE INDEX idx_notes_updated ON notes(updated_at);
CREATE INDEX idx_notes_deleted ON notes(deleted_at);
CREATE INDEX idx_notes_pinned ON notes(is_pinned) WHERE is_pinned = 1;

-- Full-text search for notes (title + content)
CREATE VIRTUAL TABLE notes_fts USING fts5(
    title, content,
    content='notes',
    content_rowid='id'
);

-- Triggers to keep FTS in sync
CREATE TRIGGER notes_fts_insert AFTER INSERT ON notes BEGIN
    INSERT INTO notes_fts(rowid, title, content) VALUES (new.id, new.title, new.content);
END;

CREATE TRIGGER notes_fts_delete AFTER DELETE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, content) VALUES ('delete', old.id, old.title, old.content);
END;

CREATE TRIGGER notes_fts_update AFTER UPDATE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, content) VALUES ('delete', old.id, old.title, old.content);
    INSERT INTO notes_fts(rowid, title, content) VALUES (new.id, new.title, new.content);
END;

-- ============================================
-- CATEGORIES
-- ============================================
CREATE TABLE categories (
    id TEXT PRIMARY KEY,                    -- UUID v4
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#A3E635',  -- Hex color
    created_at TEXT NOT NULL                -- ISO8601 UTC
);

-- Default category
INSERT INTO categories (id, name, color, created_at)
VALUES ('00000000-0000-0000-0000-000000000001', 'General', '#A3E635', datetime('now'));

-- ============================================
-- TAGS
-- ============================================
CREATE TABLE tags (
    id TEXT PRIMARY KEY,                    -- UUID v4
    name TEXT NOT NULL UNIQUE
);

CREATE INDEX idx_tags_name ON tags(name);

-- ============================================
-- NOTE_TAGS (Many-to-Many)
-- ============================================
CREATE TABLE note_tags (
    note_id TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (note_id, tag_id),
    FOREIGN KEY (note_id) REFERENCES notes(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

-- ============================================
-- GOALS
-- ============================================
CREATE TABLE goals (
    id TEXT PRIMARY KEY,                    -- UUID v4
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    goal_type TEXT NOT NULL CHECK (goal_type IN ('daily', 'weekly', 'monthly', 'long_term')),
    priority INTEGER NOT NULL DEFAULT 0,    -- 0 = low, 1 = medium, 2 = high
    start_date TEXT NOT NULL,               -- ISO8601 date (YYYY-MM-DD)
    target_date TEXT NOT NULL,              -- ISO8601 date (YYYY-MM-DD)
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'in_progress', 'completed', 'overdue')),
    progress INTEGER NOT NULL DEFAULT 0,    -- 0-100
    created_at TEXT NOT NULL,               -- ISO8601 UTC
    updated_at TEXT NOT NULL                -- ISO8601 UTC
);

CREATE INDEX idx_goals_type ON goals(goal_type);
CREATE INDEX idx_goals_status ON goals(status);
CREATE INDEX idx_goals_target_date ON goals(target_date);
CREATE INDEX idx_goals_created ON goals(created_at);

-- ============================================
-- GOAL_LOGS (Completion History)
-- ============================================
CREATE TABLE goal_logs (
    id TEXT PRIMARY KEY,                    -- UUID v4
    goal_id TEXT NOT NULL,
    completion_date TEXT NOT NULL,          -- ISO8601 date
    progress INTEGER NOT NULL DEFAULT 100,
    notes TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (goal_id) REFERENCES goals(id) ON DELETE CASCADE
);

CREATE INDEX idx_goal_logs_goal ON goal_logs(goal_id);
CREATE INDEX idx_goal_logs_date ON goal_logs(completion_date);

-- ============================================
-- HABITS
-- ============================================
CREATE TABLE habits (
    id TEXT PRIMARY KEY,                    -- UUID v4
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    frequency TEXT NOT NULL DEFAULT 'daily' CHECK (frequency IN ('daily', 'weekly', 'monthly')),
    created_at TEXT NOT NULL,               -- ISO8601 UTC
    archived_at TEXT                        -- NULL = active, ISO8601 UTC when archived
);

CREATE INDEX idx_habits_archived ON habits(archived_at);

-- ============================================
-- HABIT_LOGS (Daily Check-ins)
-- ============================================
CREATE TABLE habit_logs (
    id TEXT PRIMARY KEY,                    -- UUID v4
    habit_id TEXT NOT NULL,
    completion_date TEXT NOT NULL,          -- ISO8601 date (YYYY-MM-DD)
    completed INTEGER NOT NULL DEFAULT 1,   -- 0 = missed, 1 = completed
    UNIQUE (habit_id, completion_date),     -- Prevent duplicate check-ins
    FOREIGN KEY (habit_id) REFERENCES habits(id) ON DELETE CASCADE
);

CREATE INDEX idx_habit_logs_habit ON habit_logs(habit_id);
CREATE INDEX idx_habit_logs_date ON habit_logs(completion_date);
CREATE INDEX idx_habit_logs_completed ON habit_logs(completed) WHERE completed = 1;

-- ============================================
-- REMINDERS
-- ============================================
CREATE TABLE reminders (
    id TEXT PRIMARY KEY,                    -- UUID v4
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    scheduled_at TEXT NOT NULL,             -- ISO8601 UTC
    recurrence TEXT NOT NULL DEFAULT 'none' CHECK (recurrence IN ('none', 'daily', 'weekly')),
    is_enabled INTEGER NOT NULL DEFAULT 1,  -- 0 = disabled, 1 = enabled
    notification_id INTEGER,                -- Android notification ID
    created_at TEXT NOT NULL,               -- ISO8601 UTC
    updated_at TEXT NOT NULL                -- ISO8601 UTC
);

CREATE INDEX idx_reminders_scheduled ON reminders(scheduled_at);
CREATE INDEX idx_reminders_enabled ON reminders(is_enabled) WHERE is_enabled = 1;
CREATE INDEX idx_reminders_recurrence ON reminders(recurrence);

-- ============================================
-- SETTINGS
-- ============================================
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL                -- ISO8601 UTC
);

-- Default settings
INSERT INTO settings (key, value, updated_at) VALUES
    ('theme', 'dark', datetime('now')),
    ('first_run', 'true', datetime('now')),
    ('backup_auto', 'false', datetime('now')),
    ('notification_sound', 'default', datetime('now'));