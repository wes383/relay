//! Narrow-layout calendar day panel side-sheet lifecycle tests.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::animation::SHEET_CLOSE_DURATION;
use crate::storage::{StoredState, UserSettings};

const TODAY: &str = "2026-12-26";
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

fn narrow_app() -> RelayApp {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, fake_monotonic),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (430.0, 932.0),
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    });
    app
}

#[test]
fn narrow_more_button_opens_day_panel_sheet_and_close_animates_out() {
    let mut app = narrow_app();
    let _ = app.update(Message::CalendarDayPanelOpen(TODAY.to_owned()));
    assert_eq!(app.calendar_day(), Some(TODAY));
    assert!(app.calendar_day_sheet());
    assert!(app.task_sheet_open());
    advance(100);
    let _ = app.update(Message::FrameTick);

    let _ = app.update(Message::CalendarDayPanelClose);
    assert!(!app.task_sheet_open());
    assert!(
        app.calendar_day_sheet(),
        "date stays painted during the slide-out"
    );
    advance(SHEET_CLOSE_DURATION.as_millis() as u64 + 10);
    let _ = app.update(Message::FrameTick);
    assert_eq!(app.calendar_day(), None);
    assert!(!app.calendar_day_sheet());
}

#[test]
fn escape_closes_narrow_day_panel_sheet() {
    let mut app = narrow_app();
    let _ = app.update(Message::CalendarDayPanelOpen(TODAY.to_owned()));
    assert!(app.task_sheet_open());
    advance(100);
    let _ = app.update(Message::FrameTick);
    let _ = app.update(Message::Escape);
    assert!(!app.task_sheet_open());
    advance(SHEET_CLOSE_DURATION.as_millis() as u64 + 10);
    let _ = app.update(Message::FrameTick);
    assert_eq!(app.calendar_day(), None);
}
