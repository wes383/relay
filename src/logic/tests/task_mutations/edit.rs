use super::helpers::{find_task, make_data, make_task};
use crate::logic::limits::{MAX_TASK_DESCRIPTION_CHARS, MAX_TASK_TITLE_CHARS, clamp_chars};
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::task_mutations::{
    add_subtask, delete_subtask, set_task_completed_at, set_task_description, set_task_due,
    set_task_list, set_task_priority, set_task_recurrence, set_task_title, toggle_subtask,
};
use crate::logic::workspace_data::{Subtask, TaskPriority};

#[test]
fn scalar_fields_update_only_the_target_task() {
    let data = make_data(
        vec![
            make_task("a", |_| {}),
            make_task("b", |task| task.title = "old".to_string()),
        ],
        vec![],
    );
    let data = set_task_title(&data, "b", "new").expect("updated");
    let data = set_task_description(&data, "b", "details").expect("updated");
    let data = set_task_list(&data, "b", "personal").expect("updated");
    let data = set_task_priority(&data, "b", TaskPriority::P1).expect("updated");
    let data = set_task_completed_at(&data, "b", 1234).expect("updated");

    assert_eq!(find_task(&data, "a").title, "a");
    let task = find_task(&data, "b");
    assert_eq!(task.title, "new");
    assert_eq!(task.description, "details");
    assert_eq!(task.list_id, "personal");
    assert_eq!(task.priority, TaskPriority::P1);
    assert_eq!(task.completed_at, Some(1234));
}

#[test]
fn title_and_description_are_clamped_to_character_limits() {
    let data = make_data(vec![make_task("t", |_| {})], vec![]);
    let long_title = "标".repeat(MAX_TASK_TITLE_CHARS + 10);
    let long_description = "述".repeat(MAX_TASK_DESCRIPTION_CHARS + 10);
    let data = set_task_title(&data, "t", &long_title).expect("updated");
    let data = set_task_description(&data, "t", &long_description).expect("updated");
    let task = find_task(&data, "t");
    assert_eq!(task.title, clamp_chars(&long_title, MAX_TASK_TITLE_CHARS));
    assert_eq!(task.title.chars().count(), MAX_TASK_TITLE_CHARS);
    assert_eq!(task.description.chars().count(), MAX_TASK_DESCRIPTION_CHARS);
}

#[test]
fn unknown_task_returns_none() {
    let data = make_data(vec![], vec![]);
    assert!(set_task_title(&data, "missing", "x").is_none());
    assert!(set_task_due(&data, "missing", Some("2026-12-24"), None).is_none());
}

#[test]
fn clearing_due_date_clears_time_and_recurrence() {
    let data = make_data(
        vec![make_task("t", |task| {
            task.due_date = Some("2026-12-24".to_string());
            task.due_time = Some("09:30".to_string());
            task.recurrence = Some(RecurrenceRule::simple(RecurrenceFreq::Daily, 1));
        })],
        vec![],
    );
    let next = set_task_due(&data, "t", None, Some("09:30")).expect("updated");
    let task = find_task(&next, "t");
    assert_eq!(task.due_date, None);
    assert_eq!(task.due_time, None);
    assert_eq!(task.recurrence, None);
}

#[test]
fn moving_due_date_reanchors_monthly_recurrence() {
    let rule = RecurrenceRule::simple(RecurrenceFreq::Monthly, 1);
    let data = make_data(
        vec![make_task("t", |task| {
            task.due_date = Some("2026-01-31".to_string());
            task.recurrence = Some(rule);
        })],
        vec![],
    );
    let next = set_task_due(&data, "t", Some("2026-02-10"), Some("08:00")).expect("updated");
    let task = find_task(&next, "t");
    assert_eq!(task.due_date.as_deref(), Some("2026-02-10"));
    assert_eq!(task.due_time.as_deref(), Some("08:00"));
    assert_eq!(
        task.recurrence.as_ref().and_then(|r| r.anchor_day),
        Some(10)
    );
}

#[test]
fn setting_recurrence_without_due_defaults_to_today() {
    let data = make_data(vec![make_task("t", |_| {})], vec![]);
    let rule = RecurrenceRule::simple(RecurrenceFreq::Daily, 1);
    let next = set_task_recurrence(&data, "t", Some(rule.clone()), "2026-12-23").expect("updated");
    let task = find_task(&next, "t");
    assert_eq!(task.due_date.as_deref(), Some("2026-12-23"));
    assert_eq!(task.due_time, None);
    assert_eq!(task.recurrence, Some(rule));

    let cleared = set_task_recurrence(&next, "t", None, "2026-12-23").expect("updated");
    assert_eq!(find_task(&cleared, "t").recurrence, None);
    assert_eq!(
        find_task(&cleared, "t").due_date.as_deref(),
        Some("2026-12-23")
    );
}

#[test]
fn subtasks_can_be_added_toggled_and_deleted() {
    let data = make_data(vec![make_task("t", |_| {})], vec![]);
    let data = add_subtask(
        &data,
        "t",
        Subtask {
            id: "s1".to_string(),
            title: "step".to_string(),
            done: false,
        },
    )
    .expect("added");
    let data = toggle_subtask(&data, "t", "s1").expect("toggled");
    assert!(find_task(&data, "t").subtasks[0].done);
    let data = toggle_subtask(&data, "t", "s1").expect("toggled");
    assert!(!find_task(&data, "t").subtasks[0].done);
    let data = delete_subtask(&data, "t", "s1").expect("deleted");
    assert!(find_task(&data, "t").subtasks.is_empty());
}
