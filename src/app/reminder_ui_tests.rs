//! Deterministic tests for the inspector reminder popover and the task
//! dialog reminder field (preset/custom selection, validation, reset rules).

use std::cell::Cell;
use std::time::Instant;

use iced::theme::Mode;

use super::{BootConfig, Clock, InspectorPopover, Message, RelayApp};
use crate::logic::date_key::local_timestamp_for_date_key;
use crate::logic::reminder::ReminderChoice;
use crate::logic::startup::StartupView;
use crate::logic::workspace_data::Task;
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

fn boot_with_task(configure: impl FnOnce(&mut Task)) -> RelayApp {
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), SEED_MS);
    state.settings.startup_view = StartupView::All;
    let task = state.data.tasks.first_mut().expect("seed task");
    task.due_date = Some(TODAY.to_string());
    task.due_time = Some("09:30".to_string());
    task.reminder_lead_minutes = None;
    task.reminder_fired_key = None;
    task.done = false;
    task.completed_at = None;
    configure(task);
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

fn selected_task(app: &RelayApp) -> &Task {
    app.data
        .tasks
        .iter()
        .find(|task| Some(&task.id) == app.selected_task_id.as_ref())
        .expect("selected task")
}

#[test]
fn inspector_reminder_popover_sets_presets_and_custom_minutes() {
    set_now(local_timestamp_for_date_key(TODAY, 9, 30));
    let mut app = boot_with_task(|_| {});
    let task_id = seed_task(&app).id.clone();
    app.selected_task_id = Some(task_id);

    let _ = app.update(Message::InspectorPopoverOpen(InspectorPopover::Reminder));
    let _ = app.update(Message::InspectorReminderSelected(Some(15)));
    assert_eq!(selected_task(&app).reminder_lead_minutes, Some(15));
    assert!(app.inspector.popover.is_none());

    let _ = app.update(Message::InspectorPopoverOpen(InspectorPopover::Reminder));
    let _ = app.update(Message::InspectorReminderCustomChanged("x0y7z".to_string()));
    assert_eq!(app.inspector.reminder_custom_input, "07");
    let _ = app.update(Message::InspectorReminderCustomSave);
    assert_eq!(selected_task(&app).reminder_lead_minutes, Some(7));
    assert!(app.inspector.popover.is_none());

    let _ = app.update(Message::InspectorPopoverOpen(InspectorPopover::Reminder));
    assert_eq!(app.inspector.reminder_custom_input, "7");
    let _ = app.update(Message::InspectorReminderCustomChanged("0".to_string()));
    let _ = app.update(Message::InspectorReminderCustomSave);
    assert_eq!(
        selected_task(&app).reminder_lead_minutes,
        Some(7),
        "out-of-range custom minutes are rejected"
    );
    assert_eq!(app.inspector.popover, Some(InspectorPopover::Reminder));

    let _ = app.update(Message::InspectorReminderSelected(None));
    assert_eq!(selected_task(&app).reminder_lead_minutes, None);
    assert!(app.inspector.popover.is_none());
}

#[test]
fn task_dialog_submit_saves_reminder_and_validates_custom_minutes() {
    set_now(local_timestamp_for_date_key(TODAY, 9, 30));
    let mut app = boot_with_task(|_| {});
    let before = app.data.tasks.len();
    let _ = app.update(Message::StartNewTask);
    assert!(app.task_dialog.is_some());
    let _ = app.update(Message::TaskDialogTitleChanged("Call bank".to_string()));
    let _ = app.update(Message::TaskDialogDueDateChanged(TODAY.to_string()));
    let _ = app.update(Message::TaskDialogDueTimeChanged("10:00".to_string()));
    let _ = app.update(Message::TaskDialogReminderSelected(ReminderChoice::Custom));
    let _ = app.update(Message::TaskDialogReminderCustomChanged(
        "99999".to_string(),
    ));
    let _ = app.update(Message::TaskDialogSubmit);
    assert_eq!(app.data.tasks.len(), before, "invalid custom blocks submit");
    let dialog = app.task_dialog.as_ref().expect("dialog remains open");
    assert_eq!(
        dialog.error,
        Some(messages(app.settings.locale).reminder.custom_invalid_error)
    );

    let _ = app.update(Message::TaskDialogReminderCustomChanged("7".to_string()));
    let _ = app.update(Message::TaskDialogSubmit);
    let created = app
        .data
        .tasks
        .iter()
        .find(|task| task.title == "Call bank")
        .expect("created task");
    assert_eq!(created.reminder_lead_minutes, Some(7));
    assert_eq!(created.due_time.as_deref(), Some("10:00"));
}

#[test]
fn task_dialog_clearing_due_time_resets_reminder_selection() {
    set_now(local_timestamp_for_date_key(TODAY, 9, 30));
    let mut app = boot_with_task(|task| task.reminder_lead_minutes = Some(30));
    let task_id = seed_task(&app).id.clone();
    let _ = app.open_edit_task_dialog(&task_id);
    let dialog = app.task_dialog.as_ref().expect("edit dialog");
    assert_eq!(dialog.reminder_choice, ReminderChoice::MinutesBefore(30));

    let _ = app.update(Message::TaskDialogDueTimeChanged(String::new()));
    let dialog = app.task_dialog.as_ref().expect("edit dialog");
    assert_eq!(dialog.reminder_choice, ReminderChoice::None);

    let _ = app.update(Message::TaskDialogSubmit);
    let task = app
        .data
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .expect("edited task");
    assert_eq!(task.reminder_lead_minutes, None);
    assert_eq!(task.due_time, None);
}
