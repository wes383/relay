use std::collections::HashSet;
use std::sync::atomic::{AtomicI64, Ordering};

use chrono::Local;
use iced::theme::Mode;

use crate::app::{BootConfig, Message, RelayApp, TaskDialogMode};
use crate::logic::clock::Clock;
use crate::logic::i18n::Locale;
use crate::logic::recurrence::{RecurrenceFreq, RecurrencePresetId, RecurrenceStopMode};
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::TaskPriority;
use crate::storage::{StoredState, UserSettings};

static TEST_NOW_MS: AtomicI64 = AtomicI64::new(0);

fn test_wall_millis() -> i64 {
    TEST_NOW_MS.load(Ordering::Relaxed)
}

fn test_app(today: &str, hour: u32, minute: u32) -> RelayApp {
    let local_ms = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d")
        .expect("valid test date")
        .and_hms_opt(hour, minute, 0)
        .expect("valid test time")
        .and_local_timezone(Local)
        .single()
        .expect("unambiguous local time")
        .timestamp_millis();
    TEST_NOW_MS.store(local_ms, Ordering::Relaxed);
    let settings = UserSettings {
        locale: Locale::Zh,
        week_start: WeekStart::Monday,
        ..UserSettings::detect_from_languages(&["zh-CN"])
    };
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(today.to_owned()),
        clock: Clock::new(test_wall_millis, std::time::Instant::now),
        settings_override: Some(settings.clone()),
        initial_state: Some(StoredState::fresh_with_clock(today, settings, local_ms)),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: Some(Mode::Light),
    });
    app
}

fn send(app: &mut RelayApp, message: Message) {
    drop(app.update(message));
}

fn task_ids(app: &RelayApp) -> HashSet<String> {
    app.data.tasks.iter().map(|task| task.id.clone()).collect()
}

fn added_task<'a>(
    app: &'a RelayApp,
    before: &HashSet<String>,
) -> &'a crate::logic::workspace_data::Task {
    let added: Vec<_> = app
        .data
        .tasks
        .iter()
        .filter(|task| !before.contains(&task.id))
        .collect();
    assert_eq!(added.len(), 1);
    added[0]
}

#[test]
fn c_opens_quick_add_and_submit_creates_parsed_task() {
    let mut app = test_app("2026-12-25", 10, 0);
    send(&mut app, Message::SelectList("life".to_owned()));
    let nav_before = app.active_nav();
    let list_before = app.active_list_id().map(str::to_owned);
    let selected_before = app.selected_task_id().map(str::to_owned);
    let count_before = app.data.tasks.len();
    let ids_before = task_ids(&app);

    send(&mut app, Message::MenuTypeahead('c'));
    assert!(app.quick_add().is_some());
    assert!(app.task_dialog.is_none());
    assert_eq!(app.quick_add().unwrap().resolved_list_id(), Some("life"));
    assert_eq!(app.quick_add().unwrap().input, "");

    send(
        &mut app,
        Message::QuickAddInputChanged("明天 15:30 写周报 #工作 p1".to_owned()),
    );
    {
        let state = app.quick_add().unwrap();
        assert_eq!(state.parsed.clean_title, "写周报");
        assert_eq!(state.parsed.due_date.as_deref(), Some("2026-12-26"));
        assert_eq!(state.parsed.due_time.as_deref(), Some("15:30"));
        assert_eq!(state.parsed.priority, Some(TaskPriority::P1));
        assert_eq!(state.parsed.list_id.as_deref(), Some("work"));
        assert_eq!(state.resolved_list_id(), Some("work"));
    }

    // Global shortcuts stay inert while the quick-add overlay is open.
    send(&mut app, Message::MenuTypeahead('c'));
    send(&mut app, Message::StartNewTask);
    assert!(app.task_dialog.is_none());
    assert_eq!(app.data.tasks.len(), count_before);

    send(&mut app, Message::QuickAddSubmit);
    assert_eq!(app.data.tasks.len(), count_before + 1);
    let task = added_task(&app, &ids_before);
    assert_eq!(task.title, "写周报");
    assert_eq!(task.description, "");
    assert_eq!(task.list_id, "work");
    assert_eq!(task.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(task.due_time.as_deref(), Some("15:30"));
    assert_eq!(task.priority, TaskPriority::P1);
    assert!(task.recurrence.is_none());
    assert_eq!(app.active_nav(), nav_before);
    assert_eq!(app.active_list_id().map(str::to_owned), list_before);
    assert_eq!(app.selected_task_id().map(str::to_owned), selected_before);
    let state = app.quick_add().unwrap();
    assert_eq!(state.input, "");
    assert_eq!(state.parsed.clean_title, "");
    assert!(!state.parsed.has_recognition());
}

#[test]
fn submit_uses_default_list_falls_back_and_keeps_bar_open_for_next_task() {
    let mut app = test_app("2026-12-25", 10, 0);
    send(&mut app, Message::SelectList("life".to_owned()));
    send(&mut app, Message::QuickAddOpen);
    assert!(app.quick_add().is_some());

    let mut known = task_ids(&app);
    send(&mut app, Message::QuickAddInputChanged("买牛奶".to_owned()));
    send(&mut app, Message::QuickAddSubmit);
    {
        let first = added_task(&app, &known);
        assert_eq!(first.title, "买牛奶");
        assert_eq!(first.list_id, "life");
        assert_eq!(first.priority, TaskPriority::P4);
        assert_eq!(first.due_date, None);
        known.insert(first.id.clone());
    }
    assert!(app.quick_add().is_some());

    send(
        &mut app,
        Message::QuickAddInputChanged("每天 跑步 共3次".to_owned()),
    );
    send(&mut app, Message::QuickAddSubmit);
    let second = added_task(&app, &known);
    assert_eq!(second.title, "跑步");
    assert_eq!(second.list_id, "life");
    assert_eq!(second.due_date.as_deref(), Some("2026-12-25"));
    let rule = second.recurrence.as_ref().expect("daily recurrence");
    assert_eq!(rule.freq, RecurrenceFreq::Daily);
    assert_eq!(rule.max_occurrences, Some(3));
    assert_eq!(app.quick_add().unwrap().input, "");
}

#[test]
fn submit_ignores_blank_title_and_stale_list_falls_back_to_first() {
    let mut app = test_app("2026-12-25", 10, 0);
    let first_list = app.data.lists[0].id.clone();
    send(&mut app, Message::QuickAddOpen);
    let count_before = app.data.tasks.len();

    let ids_before = task_ids(&app);

    send(&mut app, Message::QuickAddInputChanged("   ".to_owned()));
    send(&mut app, Message::QuickAddSubmit);
    assert_eq!(app.data.tasks.len(), count_before);
    assert_eq!(app.quick_add().unwrap().input, "   ");

    send(
        &mut app,
        Message::QuickAddInputChanged("整理桌面".to_owned()),
    );
    send(&mut app, Message::QuickAddSubmit);
    let task = added_task(&app, &ids_before);
    assert_eq!(task.list_id, first_list);
}

#[test]
fn modal_guards_are_mutual_between_quick_add_and_command_palette() {
    let mut app = test_app("2026-12-25", 10, 0);
    send(&mut app, Message::CommandPaletteOpen);
    assert!(app.command_palette().is_some());

    send(&mut app, Message::QuickAddOpen);
    send(&mut app, Message::MenuTypeahead('c'));
    send(&mut app, Message::MenuTypeahead('q'));
    assert!(app.quick_add().is_none());

    send(&mut app, Message::CommandPaletteClose);
    // Let the palette close animation finish before opening quick add.
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        send(&mut app, Message::FrameTick);
    }
    assert!(app.command_palette().is_none());

    // `q` no longer opens quick add; `c` does.
    send(&mut app, Message::MenuTypeahead('q'));
    assert!(app.quick_add().is_none());
    send(&mut app, Message::MenuTypeahead('c'));
    assert!(app.quick_add().is_some());
    send(&mut app, Message::CommandPaletteOpen);
    assert!(app.command_palette().is_none());

    // Closing quick add starts the overlay fade and clears on a later tick.
    send(&mut app, Message::QuickAddClose);
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        send(&mut app, Message::FrameTick);
    }
    assert!(app.quick_add().is_none());
}

#[test]
fn details_opens_prefilled_create_dialog_from_natural_language_input() {
    let mut app = test_app("2026-12-25", 10, 0);
    send(&mut app, Message::SelectList("life".to_owned()));
    let ids_before = task_ids(&app);

    send(&mut app, Message::MenuTypeahead('c'));
    send(
        &mut app,
        Message::QuickAddInputChanged("明天 15:30 写周报 #工作 p1".to_owned()),
    );
    send(&mut app, Message::QuickAddOpenDetails);

    assert!(app.quick_add().is_none());
    let dialog = app.task_dialog.as_ref().expect("task dialog opens");
    assert_eq!(dialog.mode, TaskDialogMode::Create);
    assert_eq!(dialog.title, "写周报");
    assert_eq!(dialog.description.text().trim(), "");
    assert_eq!(dialog.list_id, "work");
    assert_eq!(dialog.due_date, "2026-12-26");
    assert_eq!(dialog.due_time, "15:30");
    assert_eq!(dialog.priority, TaskPriority::P1);
    assert_eq!(dialog.recurrence.preset, RecurrencePresetId::None);
    assert_eq!(dialog.initial_due_date, "2026-12-26");
    assert!(dialog.error.is_none());
    assert_eq!(task_ids(&app), ids_before);
}

#[test]
fn details_carries_recurrence_and_blank_input_opens_empty_dialog_with_default_list() {
    let mut app = test_app("2026-12-25", 10, 0);
    send(&mut app, Message::SelectList("life".to_owned()));
    let ids_before = task_ids(&app);
    send(&mut app, Message::QuickAddOpen);
    send(
        &mut app,
        Message::QuickAddInputChanged("每天 跑步 共3次".to_owned()),
    );
    send(&mut app, Message::QuickAddOpenDetails);

    assert!(app.quick_add().is_none());
    {
        let dialog = app.task_dialog.as_ref().expect("task dialog opens");
        assert_eq!(dialog.title, "跑步");
        assert_eq!(dialog.list_id, "life");
        assert_eq!(dialog.due_date, "2026-12-25");
        assert_eq!(dialog.due_time, "");
        assert_eq!(dialog.priority, TaskPriority::P4);
        assert_eq!(dialog.recurrence.preset, RecurrencePresetId::Daily);
        assert_eq!(dialog.recurrence.stop_mode, RecurrenceStopMode::Count);
        assert_eq!(dialog.recurrence.max_occurrences, "3");
    }
    send(&mut app, Message::TaskDialogSubmit);
    let task = added_task(&app, &ids_before);
    assert_eq!(task.title, "跑步");
    assert_eq!(task.list_id, "life");
    assert_eq!(task.due_date.as_deref(), Some("2026-12-25"));
    let rule = task.recurrence.as_ref().expect("daily recurrence");
    assert_eq!(rule.freq, RecurrenceFreq::Daily);
    assert_eq!(rule.max_occurrences, Some(3));

    let mut blank = test_app("2026-12-25", 10, 0);
    send(&mut blank, Message::SelectList("life".to_owned()));
    let count_before = blank.data.tasks.len();
    send(&mut blank, Message::MenuTypeahead('c'));
    send(&mut blank, Message::QuickAddInputChanged("   ".to_owned()));
    send(&mut blank, Message::QuickAddOpenDetails);

    assert!(blank.quick_add().is_none());
    let dialog = blank.task_dialog.as_ref().expect("task dialog opens");
    assert_eq!(dialog.mode, TaskDialogMode::Create);
    assert_eq!(dialog.title, "");
    assert_eq!(dialog.list_id, "life");
    assert_eq!(dialog.due_date, "");
    assert_eq!(dialog.due_time, "");
    assert_eq!(dialog.priority, TaskPriority::P4);
    assert_eq!(dialog.recurrence.preset, RecurrencePresetId::None);
    assert_eq!(blank.data.tasks.len(), count_before);
}
