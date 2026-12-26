//! Compact quick-capture window lifecycle and submission tests.

use iced::advanced::input_method::Event as ImeEvent;
use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, TaskPriority};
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

fn test_app() -> RelayApp {
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    state.data = AppData {
        lists: vec![list("work", "Work"), list("home", "Home")],
        tasks: Vec::new(),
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
fn quick_capture_submits_parsed_task_and_closes_window() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    assert!(app.quick_capture_add().is_some());
    assert!(app.quick_capture_window_id().is_some());

    let _ = app.update(Message::QuickCaptureInputChanged(
        "Buy milk #home p1".to_owned(),
    ));
    let _ = app.update(Message::QuickCaptureSubmit);

    assert!(app.quick_capture_window_id().is_none());
    assert!(app.quick_capture_add().is_none());
    assert_eq!(app.data.tasks.len(), 1);
    let task = &app.data.tasks[0];
    assert_eq!(task.title, "Buy milk");
    assert_eq!(task.list_id, "home");
    assert_eq!(task.priority, TaskPriority::P1);
}

#[test]
fn blank_quick_capture_keeps_window_open_and_creates_nothing() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let _ = app.update(Message::QuickCaptureInputChanged("   ".to_owned()));
    let _ = app.update(Message::QuickCaptureSubmit);
    assert!(app.quick_capture_window_id().is_some());
    assert!(app.data.tasks.is_empty());
}

#[test]
fn reopening_quick_capture_while_open_preserves_input() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let first = app.quick_capture_window_id();
    let _ = app.update(Message::QuickCaptureInputChanged("draft".to_owned()));
    let _ = app.update(Message::TrayQuickCapture);
    assert_eq!(app.quick_capture_window_id(), first);
    assert_eq!(app.quick_capture_add().unwrap().input, "draft");
}

#[test]
fn closed_capture_window_clears_state() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let id = app.quick_capture_window_id().expect("capture window");
    let _ = app.update(Message::WindowClosed(id));
    assert!(app.quick_capture_window_id().is_none());
    assert!(app.quick_capture_add().is_none());
}

#[test]
fn ime_preedit_escape_does_not_close_quick_capture_window() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let id = app.quick_capture_window_id().expect("capture window");
    let _ = app.update(Message::ImeInput(ImeEvent::Preedit(
        "ni".to_owned(),
        Some(0..2),
    )));
    let _ = app.update(Message::WindowEscape {
        window: id,
        widget_handled: false,
    });
    assert!(app.quick_capture_window_id().is_some());

    let _ = app.update(Message::ImeInput(ImeEvent::Commit("你".to_owned())));
    let _ = app.update(Message::WindowEscape {
        window: id,
        widget_handled: false,
    });
    assert!(
        app.quick_capture_window_id().is_some(),
        "post-commit guard still belongs to IME"
    );
}

#[test]
fn quick_capture_window_is_transparent_frameless_card() {
    let app = test_app();
    let settings = app.quick_capture_window_settings();
    assert!(!settings.decorations);
    assert!(settings.transparent);
    assert!(!settings.platform_specific.undecorated_shadow);
    assert_eq!(
        settings.platform_specific.corner_preference,
        iced::window::settings::platform::CornerPreference::DoNotRound
    );
    assert_eq!(settings.level, iced::window::Level::AlwaysOnTop);
    assert!(!settings.resizable);
    assert!(!settings.minimizable);
}

#[test]
fn clicking_outside_closes_quick_capture_window_after_focus() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let id = app.quick_capture_window_id().expect("capture window");
    let _ = app.update(Message::QuickCaptureFocusChanged {
        window: id,
        focused: true,
    });
    assert!(app.quick_capture_window_id().is_some());

    let _ = app.update(Message::QuickCaptureFocusChanged {
        window: id,
        focused: false,
    });
    assert!(app.quick_capture_window_id().is_none());
    assert!(app.quick_capture_add().is_none());
}

#[test]
fn blur_before_first_focus_and_other_window_focus_do_not_close_capture() {
    let mut app = test_app();
    let _ = app.update(Message::GlobalQuickCapture);
    let id = app.quick_capture_window_id().expect("capture window");
    let other = iced::window::Id::unique();

    let _ = app.update(Message::QuickCaptureFocusChanged {
        window: id,
        focused: false,
    });
    let _ = app.update(Message::QuickCaptureFocusChanged {
        window: other,
        focused: true,
    });
    let _ = app.update(Message::QuickCaptureFocusChanged {
        window: other,
        focused: false,
    });
    assert!(app.quick_capture_window_id().is_some());
}
