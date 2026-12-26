//! App-level export/import result handling and import confirmation flow.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::theme::Mode;

use super::{BootConfig, Clock, Message, RelayApp};
use crate::logic::animation::OVERLAY_CLOSE_DURATION;
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, Task, TaskPriority};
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

fn list(id: &str, name: &str) -> ListMeta {
    ListMeta {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: ListIconKey::Folder,
    }
}

fn task(id: &str, list_id: &str) -> Task {
    Task {
        id: id.to_owned(),
        title: id.to_owned(),
        description: String::new(),
        list_id: list_id.to_owned(),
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

fn imported_state() -> StoredState {
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.close_to_tray = true;
    let mut state = StoredState::fresh_with_clock(TODAY, settings, NOW_MS);
    state.data = AppData {
        lists: vec![list("work", "Work"), list("backup", "Backup")],
        tasks: vec![task("t1", "work"), task("t9", "backup")],
    };
    state
}

fn test_app() -> RelayApp {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    state.data = AppData {
        lists: vec![list("work", "Work")],
        tasks: vec![task("t1", "work")],
    };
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

fn settle_import(app: &mut RelayApp, message: Message) {
    let _ = app.update(message);
    advance(OVERLAY_CLOSE_DURATION.as_millis() as u64 + 1);
    let _ = app.update(Message::FrameTick);
}

#[test]
fn export_finish_pushes_success_and_failure_toasts() {
    let mut app = test_app();
    let path = std::path::PathBuf::from("C:/tmp/relay-export.json");
    let _ = app.update(Message::ExportFinished(Ok(Some(path))));
    assert_eq!(app.toasts().len(), 1);
    let _ = app.update(Message::ExportFinished(Ok(None)));
    assert_eq!(app.toasts().len(), 1, "cancelled dialog adds no toast");
    let _ = app.update(Message::ExportFinished(Err("disk full".to_owned())));
    assert_eq!(app.toasts().len(), 2);
}

#[test]
fn import_pick_opens_dialog_and_merge_adds_missing_items() {
    let mut app = test_app();
    let _ = app.update(Message::ImportPicked(Ok(Some(imported_state()))));
    assert!(app.pending_import().is_some());
    assert!(app.modal_open());

    settle_import(&mut app, Message::ImportConfirmMerge);
    assert!(app.pending_import().is_none());
    assert_eq!(app.data.lists.len(), 2);
    assert_eq!(app.data.tasks.len(), 2);
    assert!(app.data.tasks.iter().any(|t| t.id == "t9"));
    assert!(!app.settings.close_to_tray, "merge keeps current settings");
    assert_eq!(app.toasts().len(), 1);
}

#[test]
fn import_replace_applies_backup_data_and_settings() {
    let mut app = test_app();
    let _ = app.update(Message::ImportPicked(Ok(Some(imported_state()))));
    settle_import(&mut app, Message::ImportConfirmReplace);
    assert!(app.pending_import().is_none());
    assert_eq!(app.data.lists.len(), 2);
    assert_eq!(app.data.tasks.len(), 2);
    assert!(
        app.settings.close_to_tray,
        "replace restores backup settings"
    );
    assert_eq!(app.toasts().len(), 1);
}

#[test]
fn import_cancel_and_errors_leave_data_untouched() {
    let mut app = test_app();
    let _ = app.update(Message::ImportPicked(Ok(Some(imported_state()))));
    settle_import(&mut app, Message::ImportCancel);
    assert!(app.pending_import().is_none());
    assert_eq!(app.data.lists.len(), 1);
    assert_eq!(app.data.tasks.len(), 1);

    let _ = app.update(Message::ImportPicked(Err("bad json".to_owned())));
    assert!(app.pending_import().is_none());
    assert_eq!(app.toasts().len(), 1);
}
