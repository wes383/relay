//! Deterministic tests for reminder firing, poll cadence, notification copy,
//! and notification-click navigation.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::date_key::local_timestamp_for_date_key;
use crate::logic::reminder::{
    DueReminder, REMINDER_FAR_POLL_MS, REMINDER_NEAR_POLL_MS, reminder_signature,
};
use crate::logic::startup::StartupView;
use crate::logic::workspace_data::{NavId, Task};
use crate::storage::{StoredState, UserSettings};
use crate::strings::messages;

const TODAY: &str = "2026-12-25";
const SEED_MS: i64 = 1_767_225_600_000;

thread_local! {
    static NOW_MS: Cell<i64> = const { Cell::new(SEED_MS) };
    static NOW_INSTANT: Cell<Instant> = Cell::new(Instant::now());
}

fn set_now(ms: i64) {
    NOW_MS.with(|cell| cell.set(ms));
    NOW_INSTANT.with(|cell| cell.set(Instant::now()));
}

fn fake_wall() -> i64 {
    NOW_MS.with(Cell::get)
}

fn fake_monotonic() -> Instant {
    NOW_INSTANT.with(Cell::get)
}

fn due_ms() -> i64 {
    local_timestamp_for_date_key(TODAY, 9, 30)
}

fn boot_with_task(configure: impl FnOnce(&mut Task)) -> RelayApp {
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let state = stored_state(settings, configure);
    boot_state(state)
}

fn stored_state(mut settings: UserSettings, configure: impl FnOnce(&mut Task)) -> StoredState {
    settings.startup_view = StartupView::All;
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), SEED_MS);
    let task = state.data.tasks.first_mut().expect("seed task");
    task.due_date = Some(TODAY.to_string());
    task.due_time = Some("09:30".to_string());
    task.reminder_lead_minutes = None;
    task.reminder_fired_key = None;
    task.done = false;
    task.completed_at = None;
    configure(task);
    state
}

fn boot_state(state: StoredState) -> RelayApp {
    let settings = state.settings.clone();
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(fake_wall, fake_monotonic),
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

fn seed_task(app: &RelayApp) -> &Task {
    app.data.tasks.first().expect("seed task")
}

#[test]
fn reminder_fires_once_when_trigger_arrives() {
    set_now(due_ms());
    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(0));
    let task_id = seed_task(&app).id.clone();
    let epoch_before = app.data_epoch;

    let _ = app.update(Message::ReminderTimer);

    let task = app
        .data
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .unwrap();
    assert_eq!(
        task.reminder_fired_key.as_deref(),
        Some(reminder_signature(TODAY, "09:30", 0).as_str())
    );
    assert_ne!(app.data_epoch, epoch_before, "firing marks data dirty");
    let epoch_after = app.data_epoch;
    let _ = app.update(Message::ReminderTimer);
    assert_eq!(app.data_epoch, epoch_after, "no duplicate fire");
}

#[test]
fn reminder_waits_until_the_lead_time_trigger() {
    let due = due_ms();
    let trigger = due - 15 * 60_000;
    set_now(trigger - 1);
    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(15));
    assert_eq!(
        app.reminder_tick_interval(),
        Some(Duration::from_millis(REMINDER_NEAR_POLL_MS))
    );

    let _ = app.update(Message::ReminderTimer);
    assert_eq!(seed_task(&app).reminder_fired_key, None);

    set_now(trigger);
    let _ = app.update(Message::ReminderTimer);
    assert_eq!(
        seed_task(&app).reminder_fired_key.as_deref(),
        Some(reminder_signature(TODAY, "09:30", 15).as_str())
    );
}

#[test]
fn missed_reminders_past_grace_are_retired_on_boot() {
    let due = due_ms();
    set_now(due + crate::logic::reminder::REMINDER_GRACE_MS + 1);
    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(5));
    assert!(seed_task(&app).reminder_fired_key.is_none());

    let _ = app.update(Message::ReminderTimer);

    assert!(
        seed_task(&app).reminder_fired_key.is_some(),
        "stale reminder is marked handled without notifying"
    );
    assert_eq!(app.reminder_tick_interval(), None);
}

#[test]
fn poll_interval_follows_pending_reminders() {
    let due = due_ms();
    set_now(due - 3 * 60 * 60_000);
    let app = boot_with_task(|_| {});
    assert_eq!(app.reminder_tick_interval(), None);

    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(0));
    assert_eq!(
        app.reminder_tick_interval(),
        Some(Duration::from_millis(REMINDER_FAR_POLL_MS))
    );

    set_now(due);
    let _ = app.update(Message::ReminderTimer);
    assert_eq!(app.reminder_tick_interval(), None);
}

#[test]
fn notification_copy_uses_locale_time_and_status() {
    set_now(due_ms() - 15 * 60_000);
    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(15));
    let reminder = DueReminder {
        task_id: seed_task(&app).id.clone(),
        title: seed_task(&app).title.clone(),
        due_date: TODAY.to_string(),
        due_time: "09:30".to_string(),
        lead_minutes: 15,
        trigger_ms: due_ms() - 15 * 60_000,
        due_ms: due_ms(),
    };

    let en = app.build_reminder_notification(&reminder, fake_wall());
    assert_eq!(en.task_id, reminder.task_id);
    assert_eq!(
        en.status,
        (messages(app.settings.locale).reminder.due_in)(15)
    );
    assert!(en.due.contains("Dec 25"), "due line: {}", en.due);
    assert!(en.due.contains("9:30"), "due line: {}", en.due);

    app.settings.locale = crate::logic::i18n::Locale::Zh;
    let zh = app.build_reminder_notification(&reminder, due_ms());
    assert_eq!(zh.status, "现在到期");
    assert!(zh.due.contains("12月25日"), "due line: {}", zh.due);
    assert!(zh.due.contains("9:30"), "due line: {}", zh.due);
}

#[test]
fn clicking_notification_opens_task_in_its_list() {
    set_now(due_ms());
    let app_settings = UserSettings::detect_from_languages(&["en-US"]);
    let mut state = stored_state(app_settings, |task| task.reminder_lead_minutes = Some(0));
    let task = state.data.tasks.first_mut().unwrap();
    let task_id = task.id.clone();
    let list_id = task.list_id.clone();
    let mut app = boot_state(state);
    app.settings_open = true;
    app.settings_menu = Some(super::SettingsMenu::Language);
    app.selected_task_id = None;
    app.active_nav = NavId::Today;

    let _ = app.update(Message::NotificationActivated(task_id.clone()));

    assert_eq!(app.selected_task_id.as_deref(), Some(task_id.as_str()));
    assert_eq!(app.active_nav, NavId::MyTasks);
    assert_eq!(app.active_list_id.as_deref(), Some(list_id.as_str()));
    assert!(!app.settings_open);
    assert!(app.settings_menu.is_none());
    assert!(
        !app.task_sheet_open,
        "docked inspector stays docked at 1280px"
    );
}

#[test]
fn notification_click_falls_back_to_completed_for_done_tasks_and_ignores_unknown() {
    set_now(due_ms());
    let mut app = boot_with_task(|task| task.done = true);
    let task_id = seed_task(&app).id.clone();
    let _ = app.update(Message::NotificationActivated(task_id.clone()));
    assert_eq!(app.active_nav, NavId::Completed);
    assert_eq!(app.selected_task_id.as_deref(), Some(task_id.as_str()));

    let before = app.selected_task_id.clone();
    let _ = app.update(Message::NotificationActivated("missing-task".to_string()));
    assert_eq!(app.selected_task_id, before);
}
