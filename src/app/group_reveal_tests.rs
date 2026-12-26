//! List group reveal lifecycle test with a deterministic monotonic clock.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::animation::{GROUP_REVEAL_CLOSE_DURATION, GROUP_REVEAL_DURATION};
use crate::logic::startup::StartupView;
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

#[test]
fn toggle_group_animates_body_height_to_zero_and_back() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.startup_view = StartupView::All;
    let state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    let (mut app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, fake_monotonic),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    });

    let group_id = app
        .workspace_view()
        .groups
        .iter()
        .find(|group| group.collapsible != Some(false))
        .map(|group| group.id.clone())
        .expect("seed view has a collapsible group");

    assert_eq!(app.group_reveal_progress(&group_id, true), 1.0);
    let _ = app.update(Message::ToggleGroup(group_id.clone()));
    assert!(app.is_group_collapsed(&group_id));
    assert_eq!(app.group_reveal_progress(&group_id, false), 1.0);

    advance(GROUP_REVEAL_CLOSE_DURATION.as_millis() as u64 / 2);
    let _ = app.update(Message::FrameTick);
    let mid = app.group_reveal_progress(&group_id, false);
    assert!(
        mid > 0.0 && mid < 1.0,
        "expected mid-collapse progress, got {mid}"
    );

    advance(GROUP_REVEAL_CLOSE_DURATION.as_millis() as u64);
    let _ = app.update(Message::FrameTick);
    assert_eq!(app.group_reveal_progress(&group_id, false), 0.0);

    let _ = app.update(Message::ToggleGroup(group_id.clone()));
    assert!(!app.is_group_collapsed(&group_id));
    advance(GROUP_REVEAL_DURATION.as_millis() as u64);
    let _ = app.update(Message::FrameTick);
    assert_eq!(app.group_reveal_progress(&group_id, true), 1.0);
}
