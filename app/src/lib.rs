//! NoteGoal Android App Entry Point
//! This is the `cdylib` entry point called by Android's NativeActivity.

use slint::android::AndroidApp;
use std::sync::{Arc, Mutex, OnceLock};

use notegoal_core::{initialize_database, repositories::open_database};
use std::path::PathBuf;

static APP: OnceLock<slint::ComponentHandle<AppWindow>> = OnceLock::new();

// Global database connection
static DB: OnceLock<Arc<Mutex<rusqlite::Connection>>> = OnceLock::new();

slint::include_modules!();

#[no_mangle]
fn android_main(app: AndroidApp) {
    // Initialize logging
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    log::info!("NoteGoal starting...");

    // Initialize database
    let db_path = get_database_path();
    let conn = initialize_database(&db_path).expect("Failed to initialize database");
    DB.set(Arc::new(Mutex::new(conn))).ok();

    // Initialize Slint with the Android app
    slint::android::init(app.clone()).expect("Failed to initialize Slint Android backend");

    // Create the main window
    let main_window = AppWindow::new().expect("Failed to create AppWindow");

    // Set up the UI
    setup_ui(&main_window);

    // Show the window
    main_window.run().expect("Failed to run Slint event loop");

    // Store for potential later access
    APP.set(main_window).ok();

    log::info!("NoteGoal event loop ended");
}

/// Desktop entry point for testing
pub fn desktop_main() -> Result<(), slint::PlatformError> {
    let main_window = AppWindow::new()?;
    setup_ui(&main_window);
    main_window.run()?;
    Ok(())
}

fn get_database_path() -> PathBuf {
    // Use Android app-private storage
    let mut path = PathBuf::from("/data/data/com.notegoal.app/databases");
    std::fs::create_dir_all(&path).ok();
    path.push("notegoal.db");
    path
}

fn setup_ui(window: &AppWindow) {
    // Load initial data
    load_dashboard_data(window);
    load_notes(window);

    // Set initial screen to dashboard
    window.set_current_screen(ScreenVariant::Dashboard);

    // Handle navigation
    window.on_navigate(|screen: ScreenVariant| {
        if let Some(app) = APP.get() {
            app.set_current_screen(screen);
            match screen {
                ScreenVariant::Notes => load_notes(app.as_ref()),
                ScreenVariant::Goals => load_goals(app.as_ref()),
                ScreenVariant::Habits => load_habits(app.as_ref()),
                ScreenVariant::Dashboard => load_dashboard_data(app.as_ref()),
                _ => {}
            }
        }
    });

    // Note callbacks
    window.on_create_note(|| {
        if let Some(app) = APP.get() {
            open_note_editor(app.as_ref(), None);
        }
    });

    window.on_create_goal(|| {
        if let Some(app) = APP.get() {
            open_goal_editor(app.as_ref(), None);
        }
    });

    window.on_create_habit(|| {
        if let Some(app) = APP.get() {
            open_habit_editor(app.as_ref(), None);
        }
    });

    // Notes screen callbacks
    let notes_screen = window.get_notes_screen();
    notes_screen.on_create_note(|| {
        if let Some(app) = APP.get() {
            open_note_editor(app.as_ref(), None);
        }
    });

    notes_screen.on_edit_note(|note: NoteData| {
        if let Some(app) = APP.get() {
            open_note_editor(app.as_ref(), Some(note));
        }
    });

    notes_screen.on_delete_note(|note: NoteData| {
        delete_note(note);
        if let Some(app) = APP.get() {
            load_notes(app.as_ref());
        }
    });

    notes_screen.on_toggle_pin(|note: NoteData| {
        toggle_pin(note);
        if let Some(app) = APP.get() {
            load_notes(app.as_ref());
        }
    });

    notes_screen.on_toggle_favourite(|note: NoteData| {
        toggle_favourite(note);
        if let Some(app) = APP.get() {
            load_notes(app.as_ref());
        }
    });

    notes_screen.on_restore_note(|note: NoteData| {
        restore_note(note);
        if let Some(app) = APP.get() {
            load_notes(app.as_ref());
        }
    });

    notes_screen.on_search_notes(|query: std::string::String| {
        search_notes(&APP.get().unwrap(), query.as_str());
    });

    // Note editor callbacks
    let editor = window.get_note_editor();
    editor.on_save_note(|note: NoteData| {
        save_note(note);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Notes);
            load_notes(app.as_ref());
        }
    });

    editor.on_go_back(|| {
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Notes);
        }
    });

    editor.on_delete_note(|note: NoteData| {
        delete_note(note);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Notes);
            load_notes(app.as_ref());
        }
    });

    // Goals screen callbacks
    let goals_screen = window.get_goals_screen();
    goals_screen.on_create_goal(|| {
        if let Some(app) = APP.get() {
            open_goal_editor(app.as_ref(), None);
        }
    });

    goals_screen.on_edit_goal(|goal: GoalData| {
        if let Some(app) = APP.get() {
            open_goal_editor(app.as_ref(), Some(goal));
        }
    });

    goals_screen.on_delete_goal(|goal: GoalData| {
        delete_goal(goal);
        if let Some(app) = APP.get() {
            load_goals(app.as_ref());
        }
    });

    goals_screen.on_complete_goal(|goal: GoalData| {
        complete_goal(goal);
        if let Some(app) = APP.get() {
            load_goals(app.as_ref());
        }
    });

    // Goal editor callbacks
    let goal_editor = window.get_goal_editor();
    goal_editor.on_save_goal(|goal: GoalData| {
        save_goal(goal);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Goals);
            load_goals(app.as_ref());
        }
    });

    goal_editor.on_go_back(|| {
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Goals);
        }
    });

    goal_editor.on_delete_goal(|goal: GoalData| {
        delete_goal(goal);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Goals);
            load_goals(app.as_ref());
        }
    });

    // Habits screen callbacks
    let habits_screen = window.get_habits_screen();
    habits_screen.on_create_habit(|| {
        if let Some(app) = APP.get() {
            open_habit_editor(app.as_ref(), None);
        }
    });

    habits_screen.on_edit_habit(|habit: HabitData| {
        if let Some(app) = APP.get() {
            open_habit_editor(app.as_ref(), Some(habit));
        }
    });

    habits_screen.on_delete_habit(|habit: HabitData| {
        delete_habit(habit);
        if let Some(app) = APP.get() {
            load_habits(app.as_ref());
        }
    });

    habits_screen.on_check_in(|habit: HabitData| {
        check_in_habit(habit);
        if let Some(app) = APP.get() {
            load_habits(app.as_ref());
        }
    });

    habits_screen.on_toggle_archive(|habit: HabitData| {
        toggle_archive_habit(habit);
        if let Some(app) = APP.get() {
            load_habits(app.as_ref());
        }
    });

    // Habit editor callbacks
    let habit_editor = window.get_habit_editor();
    habit_editor.on_save_habit(|habit: HabitData| {
        save_habit(habit);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Habits);
            load_habits(app.as_ref());
        }
    });

    habit_editor.on_go_back(|| {
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Habits);
        }
    });

    habit_editor.on_delete_habit(|habit: HabitData| {
        delete_habit(habit);
        if let Some(app) = APP.get() {
            app.set_current_screen(ScreenVariant::Habits);
            load_habits(app.as_ref());
        }
    });
}

fn load_dashboard_data(window: &AppWindow) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(notes) = notegoal_core::repositories::notes::list_notes(&conn) {
        window.set_recent_notes_count(notes.len() as i32);
    }
    if let Ok(goals) = notegoal_core::repositories::goals::list_goals(&conn) {
        window.set_today_goals_count(goals.len() as i32);
    }
    if let Ok(habits) = notegoal_core::repositories::habits::list_habits(&conn, false) {
        window.set_active_habits_count(habits.len() as i32);
    }
}

fn load_notes(window: &AppWindow) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(notes) = notegoal_core::repositories::notes::list_notes(&conn) {
        let notes_data: Vec<NoteData> = notes.iter().map(|n| NoteData {
            id: n.id.to_string(),
            title: n.title.clone().into(),
            content: n.content.clone().into(),
            is_pinned: n.is_pinned,
            is_favourite: n.is_favourite,
            category_id: n.category_id.map(|id| id.to_string()).unwrap_or_default().into(),
            created_at: n.created_at.to_rfc3339().into(),
            updated_at: n.updated_at.to_rfc3339().into(),
            deleted_at: n.deleted_at.map(|d| d.to_rfc3339()).unwrap_or_default().into(),
            is_new: false,
        }).collect();

        let notes_screen = window.get_notes_screen();
        notes_screen.set_notes(notes_data.into());
    }
}

fn search_notes(window: &AppWindow, query: &str) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(notes) = notegoal_core::repositories::notes::search_notes(&conn, query) {
        let notes_data: Vec<NoteData> = notes.iter().map(|n| NoteData {
            id: n.id.to_string(),
            title: n.title.clone().into(),
            content: n.content.clone().into(),
            is_pinned: n.is_pinned,
            is_favourite: n.is_favourite,
            category_id: n.category_id.map(|id| id.to_string()).unwrap_or_default().into(),
            created_at: n.created_at.to_rfc3339().into(),
            updated_at: n.updated_at.to_rfc3339().into(),
            deleted_at: n.deleted_at.map(|d| d.to_rfc3339()).unwrap_or_default().into(),
            is_new: false,
        }).collect();

        let notes_screen = window.get_notes_screen();
        notes_screen.set_notes(notes_data.into());
    }
}

fn open_note_editor(window: &AppWindow, note: Option<NoteData>) {
    let editor = window.get_note_editor();

    if let Some(note) = note {
        editor.set_is_new(false);
        editor.set_note(note.clone());
        editor.set_title_text(note.title);
        editor.set_content_text(note.content);
    } else {
        editor.set_is_new(true);
        let new_note = NoteData {
            id: uuid::Uuid::new_v4().to_string().into(),
            title: "".into(),
            content: "".into(),
            is_pinned: false,
            is_favourite: false,
            category_id: "".into(),
            created_at: chrono::Utc::now().to_rfc3339().into(),
            updated_at: chrono::Utc::now().to_rfc3339().into(),
            deleted_at: "".into(),
            is_new: true,
        };
        editor.set_note(new_note);
        editor.set_title_text("".into());
        editor.set_content_text("".into());
    }

    window.set_current_screen(ScreenVariant::NoteEditor);
}

fn save_note(note: NoteData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(note.id.as_str()).unwrap();
    let mut core_note = notegoal_core::models::Note {
        id: uuid,
        title: note.title.as_str().to_string(),
        content: note.content.as_str().to_string(),
        is_pinned: note.is_pinned,
        is_favourite: note.is_favourite,
        category_id: if note.category_id.is_empty() { None } else { Some(uuid::Uuid::parse_str(note.category_id.as_str()).unwrap()) },
        created_at: chrono::DateTime::parse_from_rfc3339(note.created_at.as_str()).unwrap().with_timezone(&chrono::Utc),
        updated_at: chrono::Utc::now(),
        deleted_at: if note.deleted_at.is_empty() { None } else { Some(chrono::DateTime::parse_from_rfc3339(note.deleted_at.as_str()).unwrap().with_timezone(&chrono::Utc)) },
    };

    if note.is_new {
        notegoal_core::repositories::notes::create_note(&conn, &core_note).unwrap();
    } else {
        notegoal_core::repositories::notes::update_note(&conn, &core_note).unwrap();
    }
}

fn delete_note(note: NoteData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(note.id.as_str()).unwrap();
    notegoal_core::repositories::notes::delete_note(&conn, uuid).unwrap();
}

fn toggle_pin(note: NoteData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(note.id.as_str()).unwrap();
    notegoal_core::services::notes::toggle_pin(&conn, uuid).unwrap();
}

fn toggle_favourite(note: NoteData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(note.id.as_str()).unwrap();
    notegoal_core::services::notes::toggle_favourite(&conn, uuid).unwrap();
}

fn restore_note(note: NoteData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(note.id.as_str()).unwrap();
    notegoal_core::repositories::notes::restore_note(&conn, uuid).unwrap();
}

// Goals functions
fn load_goals(window: &AppWindow) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(goals) = notegoal_core::repositories::goals::list_goals(&conn) {
        let goals_data: Vec<GoalData> = goals.iter().map(|g| GoalData {
            id: g.id.to_string(),
            title: g.title.clone().into(),
            description: g.description.clone().into(),
            goal_type: format!("{:?}", g.goal_type).to_lowercase(),
            priority: g.priority as i32,
            start_date: g.start_date.format("%Y-%m-%d").to_string(),
            target_date: g.target_date.format("%Y-%m-%d").to_string(),
            status: format!("{:?}", g.status).to_lowercase(),
            progress: g.progress as i32,
            created_at: g.created_at.to_rfc3339().into(),
            updated_at: g.updated_at.to_rfc3339().into(),
        }).collect();

        let goals_screen = window.get_goals_screen();
        goals_screen.set_goals(goals_data.into());
    }
}

fn open_goal_editor(window: &AppWindow, goal: Option<GoalData>) {
    let editor = window.get_goal_editor();

    if let Some(goal) = goal {
        editor.set_is_new(false);
        editor.set_goal(goal.clone());
        editor.set_title_text(goal.title);
        editor.set_description_text(goal.description);
        editor.set_progress_value(goal.progress);
        editor.set_priority_index(goal.priority);
        editor.set_type_index(match goal.goal_type.as_str() {
            "daily" => 0,
            "weekly" => 1,
            "monthly" => 2,
            _ => 3,
        });
    } else {
        editor.set_is_new(true);
        let today = chrono::Utc::now().date_naive();
        let new_goal = GoalData {
            id: uuid::Uuid::new_v4().to_string().into(),
            title: "".into(),
            description: "".into(),
            goal_type: "daily".into(),
            priority: 0,
            start_date: today.format("%Y-%m-%d").to_string(),
            target_date: today.format("%Y-%m-%d").to_string(),
            status: "pending".into(),
            progress: 0,
            created_at: chrono::Utc::now().to_rfc3339().into(),
            updated_at: chrono::Utc::now().to_rfc3339().into(),
        };
        editor.set_goal(new_goal);
        editor.set_title_text("".into());
        editor.set_description_text("".into());
        editor.set_progress_value(0);
        editor.set_priority_index(0);
        editor.set_type_index(0);
    }

    window.set_current_screen(ScreenVariant::GoalEditor);
}

fn save_goal(goal: GoalData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(goal.id.as_str()).unwrap();
    let core_goal = notegoal_core::models::Goal {
        id: uuid,
        title: goal.title.as_str().to_string(),
        description: goal.description.as_str().to_string(),
        goal_type: match goal.goal_type.as_str() {
            "daily" => notegoal_core::models::GoalType::Daily,
            "weekly" => notegoal_core::models::GoalType::Weekly,
            "monthly" => notegoal_core::models::GoalType::Monthly,
            _ => notegoal_core::models::GoalType::LongTerm,
        },
        priority: match goal.priority {
            0 => notegoal_core::models::Priority::Low,
            1 => notegoal_core::models::Priority::Medium,
            _ => notegoal_core::models::Priority::High,
        },
        start_date: chrono::NaiveDate::parse_from_str(goal.start_date.as_str(), "%Y-%m-%d").unwrap(),
        target_date: chrono::NaiveDate::parse_from_str(goal.target_date.as_str(), "%Y-%m-%d").unwrap(),
        status: match goal.status.as_str() {
            "pending" => notegoal_core::models::GoalStatus::Pending,
            "in_progress" => notegoal_core::models::GoalStatus::InProgress,
            "completed" => notegoal_core::models::GoalStatus::Completed,
            _ => notegoal_core::models::GoalStatus::Overdue,
        },
        progress: goal.progress as u8,
        created_at: chrono::DateTime::parse_from_rfc3339(goal.created_at.as_str()).unwrap().with_timezone(&chrono::Utc),
        updated_at: chrono::Utc::now(),
    };

    if goal.is_new() {
        notegoal_core::repositories::goals::create_goal(&conn, &core_goal).unwrap();
    } else {
        notegoal_core::repositories::goals::update_goal(&conn, &core_goal).unwrap();
    }
}

fn delete_goal(goal: GoalData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(goal.id.as_str()).unwrap();
    notegoal_core::repositories::goals::delete_goal(&conn, uuid).unwrap();
}

fn complete_goal(goal: GoalData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(goal.id.as_str()).unwrap();
    notegoal_core::services::goals::complete_goal(&conn, uuid, 100, "Completed".to_string()).unwrap();
}

// Habits functions
fn load_habits(window: &AppWindow) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(habits) = notegoal_core::repositories::habits::list_habits(&conn, false) {
        let habits_data: Vec<HabitData> = habits.iter().map(|h| {
            let stats = notegoal_core::services::habits::get_stats(&conn, h.id).unwrap_or_default();
            let completed_today = notegoal_core::repositories::habits::get_habit_log(&conn, h.id, chrono::Utc::now().date_naive())
                .unwrap_or(None)
                .map(|l| l.completed)
                .unwrap_or(false);

            HabitData {
                id: h.id.to_string(),
                name: h.name.clone().into(),
                description: h.description.clone().into(),
                frequency: format!("{:?}", h.frequency).to_lowercase(),
                current_streak: stats.current_streak as i32,
                longest_streak: stats.longest_streak as i32,
                completion_percentage: stats.completion_percentage as i32,
                total_completed: stats.total_completed as i32,
                total_days: stats.total_days as i32,
                completed_today,
                archived: h.archived_at.is_some(),
                created_at: h.created_at.to_rfc3339().into(),
            }
        }).collect();

        let habits_screen = window.get_habits_screen();
        habits_screen.set_habits(habits_data.into());
    }
}

fn open_habit_editor(window: &AppWindow, habit: Option<HabitData>) {
    let editor = window.get_habit_editor();

    if let Some(habit) = habit {
        editor.set_is_new(false);
        editor.set_habit(habit.clone());
        editor.set_name_text(habit.name);
        editor.set_description_text(habit.description);
        editor.set_frequency_index(match habit.frequency.as_str() {
            "daily" => 0,
            "weekly" => 1,
            _ => 2,
        });
    } else {
        editor.set_is_new(true);
        let new_habit = HabitData {
            id: uuid::Uuid::new_v4().to_string().into(),
            name: "".into(),
            description: "".into(),
            frequency: "daily".into(),
            current_streak: 0,
            longest_streak: 0,
            completion_percentage: 0,
            total_completed: 0,
            total_days: 0,
            completed_today: false,
            archived: false,
            created_at: chrono::Utc::now().to_rfc3339().into(),
        };
        editor.set_habit(new_habit);
        editor.set_name_text("".into());
        editor.set_description_text("".into());
        editor.set_frequency_index(0);
    }

    window.set_current_screen(ScreenVariant::HabitEditor);
}

fn save_habit(habit: HabitData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(habit.id.as_str()).unwrap();
    let core_habit = notegoal_core::models::Habit {
        id: uuid,
        name: habit.name.as_str().to_string(),
        description: habit.description.as_str().to_string(),
        frequency: match habit.frequency.as_str() {
            "daily" => notegoal_core::models::HabitFrequency::Daily,
            "weekly" => notegoal_core::models::HabitFrequency::Weekly,
            _ => notegoal_core::models::HabitFrequency::Monthly,
        },
        created_at: chrono::DateTime::parse_from_rfc3339(habit.created_at.as_str()).unwrap().with_timezone(&chrono::Utc),
        archived_at: if habit.archived { Some(chrono::Utc::now()) } else { None },
    };

    if habit.is_new() {
        notegoal_core::repositories::habits::create_habit(&conn, &core_habit).unwrap();
    } else {
        notegoal_core::repositories::habits::update_habit(&conn, &core_habit).unwrap();
    }
}

fn delete_habit(habit: HabitData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(habit.id.as_str()).unwrap();
    notegoal_core::repositories::habits::archive_habit(&conn, uuid).unwrap();
}

fn check_in_habit(habit: HabitData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(habit.id.as_str()).unwrap();
    let today = chrono::Utc::now().date_naive();
    notegoal_core::services::habits::check_in(&conn, uuid, today, true).unwrap();
}

fn toggle_archive_habit(habit: HabitData) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    let uuid = uuid::Uuid::parse_str(habit.id.as_str()).unwrap();
    if habit.archived {
        // Unarchive - update archived_at to NULL
        conn.execute("UPDATE habits SET archived_at = NULL WHERE id = ?1", [uuid.to_string()]).unwrap();
    } else {
        notegoal_core::repositories::habits::archive_habit(&conn, uuid).unwrap();
    }
}