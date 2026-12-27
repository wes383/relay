//! App-level batch selection and bulk action lifecycle tests.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::keyboard::Modifiers;
use iced::theme::Mode;

use super::{
    BootConfig, Clock, ContextMenuAction, ContextMenuTarget, ContextSubmenuKind, MenuScope,
    Message, RelayApp,
};
use crate::logic::animation::OVERLAY_CLOSE_DURATION;
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, Task, TaskPriority};
use crate::storage::{StoredState, UserSettings};

pub(super) const TODAY: &str = "2026-12-26";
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

fn task(id: &str, list_id: &str, done: bool) -> Task {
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
        done,
        completed_at: None,
        created_at: 0,
    }
}

pub(super) fn test_app() -> RelayApp {
    FAKE_INSTANT.with(|cell| cell.set(Instant::now()));
    let settings = UserSettings::detect_from_languages(&["en-US"]);
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    state.data = AppData {
        lists: vec![list("work", "Work"), list("home", "Home")],
        tasks: vec![
            task("t1", "work", false),
            task("t2", "work", false),
            task("t3", "work", false),
            task("done", "work", true),
        ],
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

pub(super) fn select_with(app: &mut RelayApp, modifiers: Modifiers, id: &str) {
    let _ = app.update(Message::ModifiersChanged(modifiers));
    let _ = app.update(Message::SelectTask(id.to_owned()));
    let _ = app.update(Message::ModifiersChanged(Modifiers::default()));
}

#[test]
fn ctrl_click_toggles_selection_without_moving_inspector_selection() {
    let mut app = test_app();
    let inspector_before = app.selected_task_id().map(str::to_owned);
    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    assert_eq!(app.batch_selected_count(), 2);
    assert!(app.is_batch_selected("t1") && app.is_batch_selected("t2"));
    assert_eq!(app.selected_task_id().map(str::to_owned), inspector_before);
    select_with(&mut app, Modifiers::CTRL, "t1");
    assert_eq!(app.batch_selected_count(), 1);
}

#[test]
fn shift_click_selects_visible_range_from_last_clicked_anchor() {
    let mut app = test_app();
    let _ = app.update(Message::ModifiersChanged(Modifiers::default()));
    let _ = app.update(Message::SelectTask("t1".to_owned()));
    select_with(&mut app, Modifiers::SHIFT, "t3");
    assert_eq!(app.batch_selected_count(), 3);
    assert!(app.is_batch_selected("t1") && app.is_batch_selected("t3"));
    assert!(!app.is_batch_selected("done"));
}

#[test]
fn select_all_and_escape_clear_selection() {
    let mut app = test_app();
    let _ = app.update(Message::BatchSelectAll);
    assert_eq!(app.batch_selected_count(), 3);
    let _ = app.update(Message::Escape);
    assert_eq!(app.batch_selected_count(), 0);
}

#[test]
fn batch_mark_done_priority_and_move_apply_and_clear_selection() {
    let mut app = test_app();
    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::BatchMarkDone);
    assert_eq!(app.batch_selected_count(), 0);
    assert!(
        app.data
            .tasks
            .iter()
            .filter(|t| t.id == "t1" || t.id == "t2")
            .all(|t| t.done)
    );

    select_with(&mut app, Modifiers::CTRL, "t3");
    let _ = app.update(Message::BatchSetPriority(TaskPriority::P1));
    assert_eq!(
        app.data
            .tasks
            .iter()
            .find(|t| t.id == "t3")
            .unwrap()
            .priority,
        TaskPriority::P1
    );
    assert_eq!(app.batch_selected_count(), 0);

    select_with(&mut app, Modifiers::CTRL, "t3");
    let _ = app.update(Message::BatchMoveToList("home".to_owned()));
    assert_eq!(
        app.data
            .tasks
            .iter()
            .find(|t| t.id == "t3")
            .unwrap()
            .list_id,
        "home"
    );
    assert_eq!(app.batch_selected_count(), 0);
}

#[test]
fn batch_delete_confirm_removes_tasks_and_undo_restores_them() {
    let mut app = test_app();
    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::BatchRequestDelete);
    assert!(app.pending_batch_delete());
    assert!(app.modal_open());

    let _ = app.update(Message::BatchConfirmDelete);
    assert!(!app.modal_open(), "closing dialog no longer blocks input");
    advance(OVERLAY_CLOSE_DURATION.as_millis() as u64 + 1);
    let _ = app.update(Message::FrameTick);
    assert!(!app.pending_batch_delete());
    assert_eq!(app.data.tasks.len(), 2);
    assert!(!app.data.tasks.iter().any(|t| t.id == "t1" || t.id == "t2"));
    assert_eq!(app.batch_selected_count(), 0);

    let toast_id = app.toasts().last().expect("delete toast").id;
    let _ = app.update(Message::ToastUndo(toast_id));
    assert_eq!(app.data.tasks.len(), 4);
    assert!(app.data.tasks.iter().any(|t| t.id == "t1"));
}

#[test]
fn batch_more_menu_opens_above_bar_and_applies_reminder_to_due_tasks() {
    let mut app = test_app();
    let t1 = app
        .data
        .tasks
        .iter_mut()
        .find(|task| task.id == "t1")
        .unwrap();
    t1.due_date = Some(TODAY.to_owned());
    t1.due_time = Some("09:30".to_owned());
    select_with(&mut app, Modifiers::CTRL, "t1");
    select_with(&mut app, Modifiers::CTRL, "t2");
    let _ = app.update(Message::ContextMenuOpenBatch {
        position: iced::Point::new(900.0, 680.0),
    });
    assert_eq!(
        app.context_menu().map(|menu| &menu.target),
        Some(&ContextMenuTarget::Batch)
    );
    let main_rows = app.menu_rows(MenuScope::ContextMain);
    assert_eq!(
        main_rows.labels,
        vec!["Priority", "Reminder", "Move to list"]
    );

    let _ = app.update(Message::ContextMenuSubmenu(Some(
        ContextSubmenuKind::Reminder,
    )));
    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(rows.labels[1], "No reminder");
    assert_eq!(rows.labels.len(), 7);
    let _ = app.update(Message::ContextMenuAction(
        ContextMenuAction::BatchSetReminder(Some(15)),
    ));
    let t1 = app.data.tasks.iter().find(|task| task.id == "t1").unwrap();
    let t2 = app.data.tasks.iter().find(|task| task.id == "t2").unwrap();
    assert_eq!(t1.reminder_lead_minutes, Some(15));
    assert_eq!(t2.reminder_lead_minutes, None);
    assert_eq!(app.batch_selected_count(), 0);
    assert!(app.context_menu().is_none());
    assert!(
        app.toasts()
            .last()
            .is_some_and(|toast| toast.title.contains("1"))
    );
}

#[test]
fn batch_more_menu_disables_reminder_without_any_due_time_and_priority_action_clears_selection() {
    let mut app = test_app();
    select_with(&mut app, Modifiers::CTRL, "t1");
    let _ = app.update(Message::ContextMenuOpenBatch {
        position: iced::Point::new(900.0, 680.0),
    });
    let _ = app.update(Message::ContextMenuSubmenu(Some(
        ContextSubmenuKind::Reminder,
    )));
    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(rows.labels[1], "Set a due time to add a reminder");
    assert!(!rows.enabled[1]);

    let _ = app.update(Message::ContextMenuSubmenu(Some(
        ContextSubmenuKind::Priority,
    )));
    let rows = app.menu_rows(MenuScope::ContextSubmenu);
    assert_eq!(rows.labels[1], "P1");
    let _ = app.update(Message::ContextMenuAction(
        ContextMenuAction::BatchSetPriority(TaskPriority::P2),
    ));
    assert_eq!(app.data.tasks[0].priority, TaskPriority::P2);
    assert_eq!(app.batch_selected_count(), 0);
    assert!(app.context_menu().is_none());
}

#[test]
fn batch_delete_cancel_keeps_tasks() {
    let mut app = test_app();
    select_with(&mut app, Modifiers::CTRL, "t1");
    let _ = app.update(Message::BatchRequestDelete);
    let _ = app.update(Message::BatchCancelDelete);
    advance(OVERLAY_CLOSE_DURATION.as_millis() as u64 + 1);
    let _ = app.update(Message::FrameTick);
    assert!(!app.pending_batch_delete());
    assert_eq!(app.data.tasks.len(), 4);
    assert_eq!(app.batch_selected_count(), 1);
}
