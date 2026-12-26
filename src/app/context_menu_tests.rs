//! Context menu lifecycle tests with a deterministic monotonic clock.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{
    BootConfig, Clock, ContextMenuAction, ContextSubmenuKind, MenuScope, Message, RelayApp,
};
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
        system_integration: false,
        open_main_window: false,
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

fn seed_due_task(app: &mut RelayApp) -> String {
    let task = app.data.tasks.first_mut().expect("seed task");
    task.due_date = Some(TODAY.to_owned());
    task.due_time = Some("09:30".to_owned());
    task.reminder_lead_minutes = None;
    task.reminder_fired_key = None;
    task.id.clone()
}

fn open_reminder_submenu(app: &mut RelayApp, task_id: &str) {
    let _ = app.update(Message::ContextMenuOpenTask {
        task_id: task_id.to_owned(),
        position: iced::Point::new(40.0, 40.0),
    });
    let _ = app.update(Message::ContextMenuSubmenu(Some(
        ContextSubmenuKind::Reminder,
    )));
}

#[test]
fn reminder_submenu_lists_presets_without_custom_and_sets_lead() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut app = test_app();
    let task_id = seed_due_task(&mut app);
    open_reminder_submenu(&mut app, &task_id);

    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(
        &rows.labels[1..],
        &[
            "No reminder",
            "At due time",
            "5 minutes before",
            "15 minutes before",
            "30 minutes before",
            "1 hour before",
        ]
    );
    assert_eq!(rows.selected, Some(1));
    assert!(rows.enabled[1..].iter().all(|enabled| *enabled));
    assert!(!rows.labels.iter().any(|label| label.contains("Custom")));

    let _ = app.update(Message::ContextMenuAction(ContextMenuAction::SetReminder(
        task_id.clone(),
        Some(15),
    )));
    let task = app
        .data
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .expect("task");
    assert_eq!(task.reminder_lead_minutes, Some(15));
    assert!(app.context_menu_closing());

    let _ = app.update(Message::ContextMenuOpenTask {
        task_id: task_id.clone(),
        position: iced::Point::new(40.0, 40.0),
    });
    let _ = app.update(Message::ContextMenuAction(ContextMenuAction::SetReminder(
        task_id.clone(),
        None,
    )));
    let task = app
        .data
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .expect("task");
    assert_eq!(task.reminder_lead_minutes, None);
}

#[test]
fn reminder_submenu_shows_disabled_hint_without_due_time() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut app = test_app();
    let task_id = seed_due_task(&mut app);
    let task = app.data.tasks.first_mut().expect("seed task");
    task.due_date = None;
    task.due_time = None;
    open_reminder_submenu(&mut app, &task_id);

    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(rows.labels[1], "Set a due time to add a reminder");
    assert!(!rows.enabled[1]);
    assert!(rows.messages[1].is_none());
    assert_eq!(rows.selected, None);
}

#[test]
fn reminder_submenu_keeps_existing_custom_lead_checked() {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let mut app = test_app();
    let task_id = seed_due_task(&mut app);
    app.data.tasks[0].reminder_lead_minutes = Some(90);
    open_reminder_submenu(&mut app, &task_id);

    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(rows.labels.len(), 8);
    assert_eq!(rows.labels[7], "1 hour 30 minutes before");
    assert_eq!(rows.selected, Some(7));
}
