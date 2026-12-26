use super::task_mutations::helpers::{make_data, make_task, ts};
use crate::logic::date_key::{local_timestamp_for_date_key, parse_date_key};
use crate::logic::reminder::{
    MAX_REMINDER_LEAD_MINUTES, REMINDER_FAR_POLL_MS, REMINDER_NEAR_POLL_MS, REMINDER_PRESETS,
    clamp_reminder_lead_minutes, due_datetime_ms, filter_reminder_minutes_input,
    parse_custom_reminder_minutes, pending_reminder_trigger_ms, reminder_poll_interval_ms,
    reminder_signature, reminder_trigger_ms, sanitize_task_reminder, take_due_reminders,
    task_reminder_signature,
};

fn dated_task(lead: Option<u32>) -> crate::logic::workspace_data::Task {
    make_task("task-1", |task| {
        task.title = "Pay rent".to_string();
        task.due_date = Some("2026-12-26".to_string());
        task.due_time = Some("09:30".to_string());
        task.reminder_lead_minutes = lead;
    })
}

#[test]
fn due_datetime_matches_local_wall_clock_and_rejects_invalid_input() {
    let expected = local_timestamp_for_date_key("2026-12-26", 9, 30);
    assert_eq!(due_datetime_ms("2026-12-26", "09:30"), Some(expected));
    assert_eq!(due_datetime_ms("2026-12-26", "9:30"), Some(expected));
    assert_eq!(due_datetime_ms("2026-02-30", "09:30"), None);
    assert_eq!(due_datetime_ms("2026-12-26", "25:00"), None);
    assert_eq!(due_datetime_ms("", "09:30"), None);
}

#[test]
fn trigger_subtracts_lead_minutes_and_clamps_to_maximum() {
    let due = local_timestamp_for_date_key("2026-12-26", 9, 30);
    assert_eq!(reminder_trigger_ms("2026-12-26", "09:30", 0), Some(due));
    assert_eq!(
        reminder_trigger_ms("2026-12-26", "09:30", 15),
        Some(due - 15 * 60_000)
    );
    assert_eq!(
        reminder_trigger_ms("2026-12-26", "09:30", u32::MAX),
        Some(due - i64::from(MAX_REMINDER_LEAD_MINUTES) * 60_000)
    );
    assert_eq!(
        clamp_reminder_lead_minutes(u32::MAX),
        MAX_REMINDER_LEAD_MINUTES
    );
    assert_eq!(REMINDER_PRESETS, &[0, 5, 15, 30, 60]);
}

#[test]
fn custom_minutes_parser_accepts_one_to_max_and_filters_non_digits() {
    assert_eq!(parse_custom_reminder_minutes("1"), Some(1));
    assert_eq!(parse_custom_reminder_minutes(" 15 "), Some(15));
    assert_eq!(parse_custom_reminder_minutes("10080"), Some(10080));
    assert_eq!(parse_custom_reminder_minutes("0"), None);
    assert_eq!(parse_custom_reminder_minutes("10081"), None);
    assert_eq!(parse_custom_reminder_minutes(""), None);
    assert_eq!(parse_custom_reminder_minutes("-5"), None);
    assert_eq!(parse_custom_reminder_minutes("1.5"), None);
    assert_eq!(parse_custom_reminder_minutes("abc"), None);
    assert_eq!(filter_reminder_minutes_input("1a2 3b456"), "12345");
    assert_eq!(filter_reminder_minutes_input("１5"), "5");
}

#[test]
fn due_reminder_fires_once_at_trigger_and_marks_signature() {
    let mut data = make_data(vec![dated_task(Some(15))], Vec::new());
    let due = local_timestamp_for_date_key("2026-12-26", 9, 30);
    let trigger = due - 15 * 60_000;
    assert_eq!(pending_reminder_trigger_ms(&data.tasks[0]), Some(trigger));

    let (fired, changed) = take_due_reminders(&mut data, trigger - 1);
    assert!(fired.is_empty());
    assert!(!changed);

    let (fired, changed) = take_due_reminders(&mut data, trigger);
    assert!(changed);
    assert_eq!(fired.len(), 1);
    let reminder = &fired[0];
    assert_eq!(reminder.task_id, "task-1");
    assert_eq!(reminder.title, "Pay rent");
    assert_eq!(reminder.due_date, "2026-12-26");
    assert_eq!(reminder.due_time, "09:30");
    assert_eq!(reminder.lead_minutes, 15);
    assert_eq!(reminder.trigger_ms, trigger);
    assert_eq!(reminder.due_ms, due);
    assert_eq!(
        data.tasks[0].reminder_fired_key.as_deref(),
        Some(reminder_signature("2026-12-26", "09:30", 15).as_str())
    );

    let (again, changed_again) = take_due_reminders(&mut data, due + 2 * 60_000);
    assert!(again.is_empty());
    assert!(!changed_again);
    assert!(pending_reminder_trigger_ms(&data.tasks[0]).is_none());
}

#[test]
fn done_tasks_and_tasks_without_time_never_fire() {
    let mut done = dated_task(Some(0));
    done.done = true;
    let mut no_time = dated_task(Some(5));
    no_time.id = "task-2".to_string();
    no_time.due_time = None;
    let mut data = make_data(vec![done, no_time], Vec::new());
    let now = local_timestamp_for_date_key("2026-12-26", 10, 0);
    let (fired, changed) = take_due_reminders(&mut data, now);
    assert!(fired.is_empty());
    assert!(!changed);
    assert_eq!(data.tasks[1].reminder_fired_key, None);
}

#[test]
fn reminders_past_the_grace_window_are_retired_without_notifying() {
    let mut data = make_data(vec![dated_task(Some(0))], Vec::new());
    let due = local_timestamp_for_date_key("2026-12-26", 9, 30);
    let grace = crate::logic::reminder::REMINDER_GRACE_MS;

    let mut within = make_data(vec![dated_task(Some(0))], Vec::new());
    let (fired, changed) = take_due_reminders(&mut within, due + grace);
    assert!(changed);
    assert_eq!(fired.len(), 1, "firing at the end of the grace window");

    let (fired, changed) = take_due_reminders(&mut data, due + grace + 1);
    assert!(changed);
    assert!(fired.is_empty());
    assert!(data.tasks[0].reminder_fired_key.is_some());
}

#[test]
fn due_reminders_are_ordered_by_trigger_then_task_id() {
    let mut later = dated_task(Some(0));
    later.id = "task-b".to_string();
    let mut earlier = dated_task(Some(30));
    earlier.id = "task-c".to_string();
    let mut same_time = dated_task(Some(15));
    same_time.id = "task-a".to_string();
    let mut data = make_data(vec![later, earlier, same_time], Vec::new());
    let now = local_timestamp_for_date_key("2026-12-26", 9, 30);
    let (fired, _) = take_due_reminders(&mut data, now);
    let ids: Vec<&str> = fired.iter().map(|item| item.task_id.as_str()).collect();
    assert_eq!(ids, vec!["task-c", "task-a", "task-b"]);
}

#[test]
fn poll_interval_is_none_without_pending_and_tightens_near_trigger() {
    let mut data = make_data(Vec::new(), Vec::new());
    let now = ts(2026, 12, 26, 8, 0);
    assert_eq!(reminder_poll_interval_ms(&data, now), None);

    data.tasks.push(dated_task(Some(0)));
    let due = local_timestamp_for_date_key("2026-12-26", 9, 30);
    assert_eq!(
        reminder_poll_interval_ms(&data, now),
        Some(REMINDER_FAR_POLL_MS)
    );
    assert_eq!(
        reminder_poll_interval_ms(&data, due - 60_000),
        Some(REMINDER_NEAR_POLL_MS)
    );
    assert_eq!(
        reminder_poll_interval_ms(&data, due - 10 * 60_000),
        Some(REMINDER_FAR_POLL_MS)
    );
    data.tasks[0].reminder_fired_key = task_reminder_signature(&data.tasks[0]);
    assert_eq!(reminder_poll_interval_ms(&data, now), None);
    data.tasks[0].done = true;
    data.tasks[0].reminder_fired_key = None;
    assert_eq!(reminder_poll_interval_ms(&data, now), None);
}

#[test]
fn sanitize_clears_clamps_and_keeps_consistent_reminder_state() {
    let mut task = dated_task(Some(u32::MAX));
    assert!(sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_lead_minutes, Some(MAX_REMINDER_LEAD_MINUTES));

    let mut task = dated_task(Some(15));
    task.reminder_fired_key = Some("stale".to_string());
    assert!(sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_lead_minutes, Some(15));
    assert_eq!(task.reminder_fired_key, None);

    let mut task = dated_task(Some(15));
    let signature = task_reminder_signature(&task);
    task.reminder_fired_key = signature.clone();
    assert!(!sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_fired_key, signature);

    let mut task = dated_task(Some(15));
    task.due_time = None;
    task.reminder_fired_key = Some("fired".to_string());
    assert!(sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_lead_minutes, None);
    assert_eq!(task.reminder_fired_key, None);

    let mut task = dated_task(None);
    task.reminder_fired_key = Some("orphan".to_string());
    assert!(sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_fired_key, None);

    let mut task = dated_task(Some(5));
    task.due_date = Some("not-a-date".to_string());
    assert!(sanitize_task_reminder(&mut task));
    assert_eq!(task.reminder_lead_minutes, None);
    assert!(parse_date_key("2026-12-26").is_some());
}
