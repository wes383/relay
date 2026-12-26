//! Context menu lifecycle tests with a deterministic monotonic clock.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::animation::MENU_CLOSE_DURATION;
use crate::logic::startup::StartupView;
use crate::logic::workspace_data::NavId;
use crate::storage::{StoredState, UserSettings};

const TODAY: &str = "2026-12-25";
const NOW_MS: i64 = 1_767_225_600_000;

thread_local! {
    static FAKE_INSTANT: Cell<Instant> = Cell::new(Instant::now());
}

fn fake_monotonic() -> Instant {
    FAKE_INSTANT.with(Cell::get)
}

fn advance(ms: u64) {
    FAKE_INSTANT.with(|cell| cell.set(cell.get() + Duration::from_millis(ms)));
}

fn test_app() -> RelayApp {
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.startup_view = StartupView::All;
    let state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, fake_monotonic),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: Some(Mode::Light),
    });
    app
}

#[test]
fn close_marks_closing_and_unmounts_after_menu_close_duration() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut app = test_app();
    let _ = app.update(Message::SelectNav(NavId::Today));
    let task_id = app.data.tasks.first().expect("seed task").id.clone();
    let _ = app.update(Message::ContextMenuOpenTask {
        task_id,
        position: iced::Point::new(40.0, 40.0),
    });
    assert!(!app.context_menu_closing());

    let _ = app.update(Message::ContextMenuClose);
    assert!(app.context_menu.is_some());
    assert!(app.context_menu_closing());
    assert!(!app.modal_open(), "closing menu must not block modals");

    let _ = app.update(Message::FrameTick);
    assert!(app.context_menu.is_some());
    advance(MENU_CLOSE_DURATION.as_millis() as u64);
    let _ = app.update(Message::FrameTick);
    assert!(app.context_menu.is_none());
}

#[test]
fn reopening_while_closing_cancels_pending_close_deadline() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut app = test_app();
    let _ = app.update(Message::SelectNav(NavId::Today));
    let task_id = app.data.tasks.first().expect("seed task").id.clone();
    let _ = app.update(Message::ContextMenuOpenTask {
        task_id: task_id.clone(),
        position: iced::Point::new(40.0, 40.0),
    });
    let _ = app.update(Message::ContextMenuClose);
    advance(MENU_CLOSE_DURATION.as_millis() as u64 / 2);
    let _ = app.update(Message::ContextMenuOpenTask {
        task_id,
        position: iced::Point::new(80.0, 80.0),
    });
    assert!(!app.context_menu_closing());

    advance(MENU_CLOSE_DURATION.as_millis() as u64 * 2);
    let _ = app.update(Message::FrameTick);
    assert!(app.context_menu.is_some());
}
