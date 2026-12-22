//! NoteGoal Android App Entry Point
//! This is the `cdylib` entry point called by Android's NativeActivity.

use slint::android::AndroidApp;
use std::sync::{Arc, Mutex, OnceLock};

use notegoal_core::{initialize_database, services::notes as notes_service, repositories::open_database};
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
            // Load data when navigating to screens
            match screen {
                ScreenVariant::Notes => load_notes(app.as_ref()),
                ScreenVariant::Dashboard => load_dashboard_data(app.as_ref()),
                _ => {}
            }
        }
    });

    // Handle note actions
    window.on_create_note(|| {
        log::info!("Create note requested");
        if let Some(app) = APP.get() {
            open_note_editor(app.as_ref(), None);
        }
    });

    window.on_create_goal(|| {
        log::info!("Create goal requested");
    });

    window.on_create_habit(|| {
        log::info!("Create habit requested");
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
        load_notes(&APP.get().unwrap());
    });

    notes_screen.on_toggle_pin(|note: NoteData| {
        toggle_pin(note);
        load_notes(&APP.get().unwrap());
    });

    notes_screen.on_toggle_favourite(|note: NoteData| {
        toggle_favourite(note);
        load_notes(&APP.get().unwrap());
    });

    notes_screen.on_restore_note(|note: NoteData| {
        restore_note(note);
        load_notes(&APP.get().unwrap());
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
}

fn load_dashboard_data(window: &AppWindow) {
    let db = DB.get().unwrap();
    let conn = db.lock().unwrap();

    if let Ok(notes) = notegoal_core::repositories::notes::list_notes(&conn) {
        window.set_recent_notes_count(notes.len() as i32);
    }
    // TODO: Load goals, habits stats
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
        editor.set_note(note);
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

// Slint UI definition - imports external .slint files
slint::slint! {
    import { Button, Text, VerticalLayout, HorizontalLayout, Rectangle, TouchArea, TextInput, ScrollView } from "std-widgets.slint";

    // Color constants
    global Colors {
        background: #101114,
        surface: #191B20,
        elevated: #22252B,
        accent: #A3E635,
        text: #F5F5F5,
        text-secondary: #A1A1AA,
        border: #30333A,
        error: #EF4444,
    }

    // Import external components
    export component NotesScreen from "ui/notes.slint";
    export component NoteEditor from "ui/note_editor.slint";

    // Data structure for passing between Rust and Slint
    struct NoteData {
        id: string,
        title: string,
        content: string,
        is_pinned: bool,
        is_favourite: bool,
        category_id: string,
        created_at: string,
        updated_at: string,
        deleted_at: string,
        is_new: bool,
    }

    // Screen variants for navigation
    enum ScreenVariant {
        Dashboard,
        Notes,
        Goals,
        Habits,
        Calendar,
        Settings,
        NoteEditor,
    }

    component AppWindow inherits Window {
        width: 360px;
        height: 640px;
        background: Colors.background;

        property<ScreenVariant> current_screen: ScreenVariant.Dashboard;
        property<string> greeting: "Good morning";
        property<string> current_date: "December 22, 2024";
        property<int> today_goals_count: 0;
        property<int> completed_goals_count: 0;
        property<int> pending_goals_count: 0;
        property<int> active_habits_count: 0;
        property<int> daily_progress: 0;
        property<int> current_streak: 0;
        property<int> recent_notes_count: 0;

        // Child components
        property<NotesScreen> notes_screen;
        property<NoteEditor> note_editor;

        callback navigate(ScreenVariant);
        callback create_note();
        callback create_goal();
        callback create_habit();

        VerticalLayout {
            spacing: 0px;

            // Top bar with greeting and date
            Rectangle {
                background: Colors.surface;
                border-width: 0px;
                height: 80px;
                HorizontalLayout {
                    spacing: 16px;
                    padding: 16px;
                    Text {
                        text: root.greeting;
                        color: Colors.text;
                        font-size: 24px;
                        font-weight: 600;
                    }
                    HorizontalLayout {
                        alignment: right;
                        Text {
                            text: root.current_date;
                            color: Colors.text-secondary;
                            font-size: 14px;
                        }
                    }
                }
            }

            // Main content area - screen switcher
            Rectangle {
                background: Colors.background;
                property<ScreenVariant> active_screen: root.current_screen;

                // Dashboard
                if (root.current_screen == ScreenVariant.Dashboard) : VerticalLayout {
                    spacing: 16px;
                    padding: 16px;

                    // Stats cards row
                    HorizontalLayout {
                        spacing: 12px;
                        StatCard { title: "Today's Goals"; value: root.today_goals_count; accent: Colors.accent; }
                        StatCard { title: "Completed"; value: root.completed_goals_count; accent: #3B82F6; }
                    }
                    HorizontalLayout {
                        spacing: 12px;
                        StatCard { title: "Pending"; value: root.pending_goals_count; accent: #F59E0B; }
                        StatCard { title: "Active Habits"; value: root.active_habits_count; accent: #EC4899; }
                    }

                    // Progress section
                    Rectangle {
                        background: Colors.surface;
                        border-width: 1px;
                        border-color: Colors.border;
                        border-radius: 12px;
                        padding: 16px;
                        VerticalLayout {
                            spacing: 8px;
                            HorizontalLayout {
                                Text { text: "Daily Progress"; color: Colors.text; font-size: 16px; font-weight: 500; }
                                HorizontalLayout { alignment: right; Text { text: "{root.daily_progress}%"; color: Colors.accent; font-size: 16px; font-weight: 600; } }
                            }
                            Rectangle {
                                background: Colors.elevated;
                                border-radius: 4px;
                                height: 8px;
                                HorizontalLayout {
                                    Rectangle {
                                        background: Colors.accent;
                                        border-radius: 4px;
                                        width: root.daily_progress * 3px;
                                    }
                                }
                            }
                            Text { text: "Streak: {root.current_streak} days"; color: Colors.text-secondary; font-size: 14px; }
                        }
                    }

                    // Quick actions
                    Text { text: "Quick Add"; color: Colors.text; font-size: 18px; font-weight: 600; }
                    HorizontalLayout {
                        spacing: 12px;
                        QuickActionButton { text: "Note"; icon: "📝"; clicked => { root.create_note(); } }
                        QuickActionButton { text: "Goal"; icon: "🎯"; clicked => { root.create_goal(); } }
                        QuickActionButton { text: "Habit"; icon: "🔄"; clicked => { root.create_habit(); } }
                    }

                    // Recent notes
                    Text { text: "Recent Notes ({root.recent_notes_count})"; color: Colors.text; font-size: 18px; font-weight: 600; }
                    Rectangle {
                        background: Colors.surface;
                        border-width: 1px;
                        border-color: Colors.border;
                        border-radius: 12px;
                        padding: 16px;
                        Text { text: "No notes yet. Tap \"Note\" to create your first note."; color: Colors.text-secondary; font-size: 14px; }
                    }
                }

                // Notes Screen
                if (root.current_screen == ScreenVariant.Notes) : root.notes_screen {}

                // Goals Screen (placeholder)
                if (root.current_screen == ScreenVariant.Goals) : Rectangle {
                    background: Colors.background;
                    VerticalLayout {
                        alignment: center;
                        spacing: 16px;
                        Text { text: "🎯"; font-size: 48px; color: Colors.text-secondary; }
                        Text { text: "Goals - Coming Soon"; color: Colors.text-secondary; font-size: 16px; }
                    }
                }

                // Habits Screen (placeholder)
                if (root.current_screen == ScreenVariant.Habits) : Rectangle {
                    background: Colors.background;
                    VerticalLayout {
                        alignment: center;
                        spacing: 16px;
                        Text { text: "🔄"; font-size: 48px; color: Colors.text-secondary; }
                        Text { text: "Habits - Coming Soon"; color: Colors.text-secondary; font-size: 16px; }
                    }
                }

                // Calendar Screen (placeholder)
                if (root.current_screen == ScreenVariant.Calendar) : Rectangle {
                    background: Colors.background;
                    VerticalLayout {
                        alignment: center;
                        spacing: 16px;
                        Text { text: "📅"; font-size: 48px; color: Colors.text-secondary; }
                        Text { text: "Calendar - Coming Soon"; color: Colors.text-secondary; font-size: 16px; }
                    }
                }

                // Note Editor
                if (root.current_screen == ScreenVariant.NoteEditor) : root.note_editor {}
            }

            // Bottom navigation
            Rectangle {
                background: Colors.surface;
                border-width: 1px;
                border-color: Colors.border;
                height: 72px;
                HorizontalLayout {
                    spacing: 0px;
                    NavItem { text: "Home"; icon: "🏠"; selected: root.current_screen == ScreenVariant.Dashboard; clicked => { root.navigate(ScreenVariant.Dashboard); } }
                    NavItem { text: "Notes"; icon: "📝"; selected: root.current_screen == ScreenVariant.Notes; clicked => { root.navigate(ScreenVariant.Notes); } }
                    NavItem { text: "Goals"; icon: "🎯"; selected: root.current_screen == ScreenVariant.Goals; clicked => { root.navigate(ScreenVariant.Goals); } }
                    NavItem { text: "Habits"; icon: "🔄"; selected: root.current_screen == ScreenVariant.Habits; clicked => { root.navigate(ScreenVariant.Habits); } }
                    NavItem { text: "Cal"; icon: "📅"; selected: root.current_screen == ScreenVariant.Calendar; clicked => { root.navigate(ScreenVariant.Calendar); } }
                }
            }
        }
    }

    component StatCard {
        property<string> title;
        property<int> value;
        property<color> accent;
        width: 160px;
        height: 80px;
        Rectangle {
            background: Colors.surface;
            border-width: 1px;
            border-color: Colors.border;
            border-radius: 12px;
            VerticalLayout {
                padding: 12px;
                spacing: 4px;
                Text { text: root.title; color: Colors.text-secondary; font-size: 12px; }
                Text { text: "{root.value}"; color: root.accent; font-size: 28px; font-weight: 700; }
            }
        }
    }

    component QuickActionButton {
        property<string> text;
        property<string> icon;
        width: 100px;
        height: 90px;
        callback clicked;
        TouchArea {
            Rectangle {
                background: Colors.surface;
                border-width: 1px;
                border-color: Colors.border;
                border-radius: 16px;
                VerticalLayout {
                    alignment: center;
                    spacing: 8px;
                    Text { text: root.icon; font-size: 28px; }
                    Text { text: root.text; color: Colors.text; font-size: 14px; font-weight: 500; }
                }
            }
            clicked => { root.clicked(); }
        }
    }

    component NavItem {
        property<string> text;
        property<string> icon;
        property<bool> selected;
        width: 72px;
        height: 72px;
        callback clicked;
        TouchArea {
            Rectangle {
                background: root.selected ? Colors.accent : Colors.transparent;
                VerticalLayout {
                    alignment: center;
                    spacing: 4px;
                    Text { text: root.icon; font-size: 22px; color: root.selected ? Colors.background : Colors.text-secondary; }
                    Text { text: root.text; font-size: 10px; color: root.selected ? Colors.background : Colors.text-secondary; }
                }
            }
            clicked => { root.clicked(); }
        }
    }
}