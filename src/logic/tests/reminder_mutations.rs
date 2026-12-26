use super::task_mutations::helpers::{make_data, make_task, ts};
use crate::logic::date_key::local_timestamp_for_date_key;
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::reminder::{
    MAX_REMINDER_LEAD_MINUTES, reminder_trigger_ms, take_due_reminders, task_reminder_signature,
};
use crate::logic::task_mutations::{
    create_task_in_place, edit_task_in_place, set_task_due_in_place, set_task_reminder_in_place,
    toggle_task_in_place,
};
use crate::logic::workspace_data::{Task, TaskDraft, TaskPriority};

fn dated_task(lead: Option<u32>) -> Task {
    make_task("task-1", |task| {
        task.title = "Pay rent".to_string();
        task.due_date = Some("2026-12-26".to_string());
        task.due_time = Some("09:30".to_string());
        task.reminder_lead_minutes = lead;
    })
}

fn draft(lead: Option<u32>) -> TaskDraft {
    TaskDraft {
        title: "Pay rent".to_string(),
        description: String::new(),
        list_id: "work".to_string(),
        due_date: Some("2026-12-26".to_string()),
        due_time: Some("09:30".to_string()),
        reminder_lead_minutes: lead,
        priority: TaskPriority::P3,
        recurrence: None,
    }
}
#[test]
fn editing_due_or_lead_rearms_the_reminder() {
    let mut data = make_data(vec![dated_task(Some(0))], Vec::new());
    let due = local_timestamp_for_date_key("2026-12-26", 9, 30);
    take_due_reminders(&mut data, due);
    assert_eq!(
        task_reminder_signature(&data.tasks[0]).as_deref(),
        data.tasks[0].reminder_fired_key.as_deref()
    );

    assert!(set_task_reminder_in_place(&mut data, "task-1", Some(15)));
    assert_eq!(data.tasks[0].reminder_fired_key, None);
    assert_eq!(data.tasks[0].reminder_lead_minutes, Some(15));
    take_due_reminders(&mut data, due);
    assert!(data.tasks[0].reminder_fired_key.is_some());

    assert!(set_task_due_in_place(
        &mut data,
        "task-1",
        Some("2026-12-26"),
        Some("10:00")
    ));
    assert_eq!(data.tasks[0].reminder_fired_key, None);
    assert_eq!(data.tasks[0].reminder_lead_minutes, Some(15));
    let next_trigger = reminder_trigger_ms("2026-12-26", "10:00", 15).unwrap();
    let (fired, _) = take_due_reminders(&mut data, next_trigger);
    assert_eq!(fired.len(), 1);
    assert_eq!(fired[0].trigger_ms, next_trigger);
}

#[test]
fn successful_due_edits_preserve_fired_key_but_clearing_time_clears_reminder() {
    let mut data = make_data(vec![dated_task(Some(10))], Vec::new());
    data.tasks[0].reminder_fired_key = Some("old-key".to_string());
    assert!(set_task_due_in_place(
        &mut data,
        "task-1",
        Some("2026-12-26"),
        Some("09:30")
    ));
    assert_eq!(data.tasks[0].reminder_fired_key.as_deref(), Some("old-key"));
    assert_eq!(data.tasks[0].reminder_lead_minutes, Some(10));

    assert!(set_task_due_in_place(
        &mut data,
        "task-1",
        Some("2026-12-26"),
        None
    ));
    assert_eq!(data.tasks[0].reminder_lead_minutes, None);
    assert_eq!(data.tasks[0].reminder_fired_key, None);

    let mut restored = make_data(vec![dated_task(Some(10))], Vec::new());
    assert!(!set_task_reminder_in_place(
        &mut restored,
        "task-1",
        Some(10)
    ));
    assert!(set_task_reminder_in_place(
        &mut restored,
        "task-1",
        Some(12)
    ));
    assert_eq!(restored.tasks[0].reminder_lead_minutes, Some(12));
    assert!(!set_task_reminder_in_place(
        &mut restored,
        "missing",
        Some(5)
    ));
}

#[test]
fn reminder_requires_due_time_and_rejects_invalid_transitions() {
    let mut task = dated_task(None);
    task.due_time = None;
    let mut data = make_data(vec![task], Vec::new());
    assert!(!set_task_reminder_in_place(&mut data, "task-1", Some(15)));
    assert_eq!(data.tasks[0].reminder_lead_minutes, None);

    let mut task = dated_task(Some(15));
    task.reminder_fired_key = Some("fired".to_string());
    let mut data = make_data(vec![task], Vec::new());
    assert!(set_task_reminder_in_place(&mut data, "task-1", None));
    assert_eq!(data.tasks[0].reminder_lead_minutes, None);
    assert_eq!(data.tasks[0].reminder_fired_key, None);
}

#[test]
fn edit_draft_updates_reminder_and_drops_it_without_due_time() {
    let mut data = make_data(vec![dated_task(Some(0))], Vec::new());
    data.tasks[0].reminder_fired_key = Some("fired".to_string());

    assert!(edit_task_in_place(
        &mut data,
        "task-1",
        draft(Some(u32::MAX))
    ));
    assert_eq!(
        data.tasks[0].reminder_lead_minutes,
        Some(MAX_REMINDER_LEAD_MINUTES)
    );
    assert_eq!(data.tasks[0].reminder_fired_key, None);

    data.tasks[0].reminder_fired_key = Some("fired".to_string());
    let mut same = draft(data.tasks[0].reminder_lead_minutes);
    same.title = "Renamed".to_string();
    assert!(edit_task_in_place(&mut data, "task-1", same));
    assert_eq!(data.tasks[0].reminder_fired_key.as_deref(), Some("fired"));
    assert_eq!(data.tasks[0].title, "Renamed");

    let mut no_time = draft(Some(30));
    no_time.due_time = None;
    assert!(edit_task_in_place(&mut data, "task-1", no_time));
    assert_eq!(data.tasks[0].reminder_lead_minutes, None);
    assert_eq!(data.tasks[0].reminder_fired_key, None);
}

#[test]
fn create_keeps_reminder_only_with_due_time() {
    let mut data = make_data(Vec::new(), Vec::new());
    let created = create_task_in_place(&mut data, "task-1".to_string(), draft(Some(99999)), 1);
    assert_eq!(
        created.reminder_lead_minutes,
        Some(MAX_REMINDER_LEAD_MINUTES)
    );
    assert_eq!(created.reminder_fired_key, None);

    let mut no_time = draft(Some(15));
    no_time.due_time = None;
    let created = create_task_in_place(&mut data, "task-2".to_string(), no_time, 2);
    assert_eq!(created.reminder_lead_minutes, None);
}

#[test]
fn recurring_occurrence_copies_lead_but_starts_unfired() {
    let mut data = make_data(
        vec![make_task("task-1", |task| {
            task.due_date = Some("2026-12-26".to_string());
            task.due_time = Some("09:30".to_string());
            task.reminder_lead_minutes = Some(15);
            task.reminder_fired_key = Some("fired".to_string());
            task.recurrence = Some(RecurrenceRule::simple(RecurrenceFreq::Daily, 1));
        })],
        Vec::new(),
    );
    let change = toggle_task_in_place(&mut data, "task-1", ts(2026, 12, 26, 10, 0)).unwrap();
    let generated_id = change.generated_task_id.expect("next occurrence generated");
    let generated = data
        .tasks
        .iter()
        .find(|task| task.id == generated_id)
        .unwrap();
    assert_eq!(generated.reminder_lead_minutes, Some(15));
    assert_eq!(generated.reminder_fired_key, None);
    assert_ne!(generated.due_date.as_deref(), Some("2026-12-26"));
}
