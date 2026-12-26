use super::{added_task, send, task_ids, test_app};
use crate::app::{Message, TaskDialogMode};
use crate::logic::recurrence::{RecurrenceFreq, RecurrencePresetId, RecurrenceStopMode};
use crate::logic::workspace_data::TaskPriority;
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
