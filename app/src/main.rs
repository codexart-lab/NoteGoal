//! NoteGoal Android App Entry Point
//! This is the `cdylib` entry point called by Android's NativeActivity.

use slint::android::AndroidApp;
use std::sync::OnceLock;

static APP: OnceLock<slint::ComponentHandle<AppWindow>> = OnceLock::new();

slint::include_modules!();

#[no_mangle]
fn android_main(app: AndroidApp) {
    // Initialize logging
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    log::info!("NoteGoal starting...");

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

fn setup_ui(window: &AppWindow) {
    // Set initial screen to dashboard
    window.set_current_screen(ScreenVariant::Dashboard);

    // Handle navigation
    window.on_navigate(|screen: ScreenVariant| {
        if let Some(app) = APP.get() {
            app.set_current_screen(screen);
        }
    });

    // Handle note actions
    window.on_create_note(|| {
        log::info!("Create note requested");
        // TODO: Open note editor
    });

    window.on_create_goal(|| {
        log::info!("Create goal requested");
    });

    window.on_create_habit(|| {
        log::info!("Create habit requested");
    });
}

// Screen variants for navigation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ScreenVariant {
    Dashboard = 0,
    Notes = 1,
    Goals = 2,
    Habits = 3,
    Calendar = 4,
    Settings = 5,
    NoteEditor = 6,
}

// Slint UI definition
slint::slint! {
    import { Button, Text, VerticalLayout, HorizontalLayout, Rectangle, TouchArea } from "std-widgets.slint";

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

            // Main content area
            Rectangle {
                background: Colors.background;
                VerticalLayout {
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
                                        width: root.daily_progress * 3px; // 100% = 300px approx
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

                    // Recent notes placeholder
                    Text { text: "Recent Notes"; color: Colors.text; font-size: 18px; font-weight: 600; }
                    Rectangle {
                        background: Colors.surface;
                        border-width: 1px;
                        border-color: Colors.border;
                        border-radius: 12px;
                        padding: 16px;
                        Text { text: "No notes yet. Tap \"Note\" to create your first note."; color: Colors.text-secondary; font-size: 14px; }
                    }
                }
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