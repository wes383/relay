//! Platform integration state tests: close-to-tray, tray quit, hotkey/capture,
//! autostart, and settings toggles without touching the real OS services.

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, Task, TaskPriority};
use crate::storage::{StoredState, UserSettings};

const TODAY: &str = "2026-12-26";
const NOW_MS: i64 = 1_767_225_600_000;

fn list(id: &str, name: &str) -> ListMeta {
    ListMeta {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: ListIconKey::Folder,
    }
}

fn task(id: &str) -> Task {
    Task {
        id: id.to_owned(),
        title: id.to_owned(),
        description: String::new(),
        list_id: "work".to_owned(),
        due_date: None,
        due_time: None,
        reminder_lead_minutes: None,
        reminder_fired_key: None,
        priority: TaskPriority::P4,
        subtasks: Vec::new(),
        recurrence: None,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: 0,
    }
}

fn test_app(close_to_tray: bool) -> RelayApp {
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.close_to_tray = close_to_tray;
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    state.data = AppData {
        lists: vec![list("work", "Work")],
        tasks: vec![task("t1")],
    };
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, std::time::Instant::now),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    });
    app
}

#[test]
fn close_request_hides_to_tray_when_enabled_instead_of_exiting() {
    let mut app = test_app(true);
    let _ = app.update(Message::CloseRequested);
    assert!(!app.exit_requested());
    assert!(app.platform.window_hidden);

    let _ = app.update(Message::TrayOpen);
    assert!(!app.platform.window_hidden);
}

#[test]
fn close_request_exits_when_close_to_tray_is_disabled() {
    let mut app = test_app(false);
    let _ = app.update(Message::CloseRequested);
    assert!(app.exit_requested());
    assert!(!app.platform.window_hidden);
}

#[test]
fn tray_quit_bypasses_close_to_tray_and_flushes_exit() {
    let mut app = test_app(true);
    let _ = app.update(Message::TrayQuit);
    assert!(app.exit_requested());
    assert!(app.platform.force_exit);
}

#[test]
fn global_capture_opens_compact_window_without_showing_main_window() {
    let mut app = test_app(true);
    app.platform.window_hidden = true;
    let _ = app.update(Message::GlobalQuickCapture);
    assert!(app.platform.window_hidden, "main window stays hidden");
    assert!(app.quick_add.is_none(), "main overlay is not used");
    let window = app.quick_capture_window_id().expect("capture window");
    assert!(app.quick_capture_add().is_some());

    let _ = app.update(Message::WindowEscape {
        window,
        widget_handled: false,
    });
    assert!(app.quick_capture_window_id().is_none());
    assert!(app.quick_capture_add().is_none());
    assert!(app.platform.window_hidden);
}

#[test]
fn tray_capture_opens_compact_window_and_close_request_keeps_app_running() {
    let mut app = test_app(true);
    let _ = app.update(Message::TrayQuickCapture);
    assert!(app.quick_capture_add().is_some());
    let window = app.quick_capture_window_id().expect("capture window");
    let _ = app.update(Message::WindowCloseRequested(window));
    assert!(app.quick_capture_window_id().is_none());
    assert!(
        !app.exit_requested(),
        "closing capture must not exit the app"
    );
    assert!(!app.platform.window_hidden);
}

#[test]
fn settings_toggles_update_state_without_os_services() {
    let mut app = test_app(false);
    let _ = app.update(Message::SettingsSetCloseToTray(true));
    assert!(app.settings.close_to_tray);
    let _ = app.update(Message::SettingsSetAutostart(true));
    assert!(app.autostart_enabled());
    let _ = app.update(Message::SettingsSetGlobalQuickCapture(false));
    assert!(!app.settings.global_quick_capture);
}
