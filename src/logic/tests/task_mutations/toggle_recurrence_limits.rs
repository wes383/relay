use super::helpers::{daily, find_task, make_data, make_task, plain_daily, today_ts};
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::task_mutations::toggle_task_in_data;

// web test: "达到最多次数后结束循环"
#[test]
fn stops_after_max_occurrences() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.recurrence = Some(daily(|rule| rule.max_occurrences = Some(1)));
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert!(outcome.recurrence_ended);
    assert_eq!(outcome.generated_task_id, None);
    assert_eq!(outcome.next_due_date, None);
    assert_eq!(outcome.data.tasks.len(), 1);
    let original = find_task(&outcome.data, "t1");
    assert!(original.done);
    assert_eq!(original.series_id, None);
}

// web test: "未达到最多次数时继续生成"
#[test]
fn continues_before_max_occurrences() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.recurrence = Some(daily(|rule| rule.max_occurrences = Some(3)));
            task.recurrence_index = Some(2);
            task.series_id = Some("series-1".to_string());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert!(!outcome.recurrence_ended);
    assert!(outcome.generated_task_id.is_some());
    assert_eq!(outcome.data.tasks[0].recurrence_index, Some(3));
}

// web test: "超过结束日期后结束循环"
#[test]
fn stops_after_end_date() {
    let ended = toggle_task_in_data(
        &make_data(
            vec![make_task("t1", |task| {
                task.due_date = Some("2026-12-22".to_string());
                task.recurrence =
                    Some(daily(|rule| rule.end_date = Some("2026-12-22".to_string())));
            })],
            vec![],
        ),
        "t1",
        today_ts(2026, 12, 22),
    )
    .expect("ended outcome");
    assert!(ended.recurrence_ended);
    assert_eq!(ended.generated_task_id, None);
    assert_eq!(ended.data.tasks.len(), 1);

    let continues = toggle_task_in_data(
        &make_data(
            vec![make_task("t1", |task| {
                task.due_date = Some("2026-12-22".to_string());
                task.recurrence =
                    Some(daily(|rule| rule.end_date = Some("2026-12-23".to_string())));
            })],
            vec![],
        ),
        "t1",
        today_ts(2026, 12, 22),
    )
    .expect("continues outcome");
    assert!(!continues.recurrence_ended);
    assert_eq!(continues.next_due_date.as_deref(), Some("2026-12-23"));
}

// web test: "每周多选星期会被复制到新实例"
#[test]
fn weekly_weekdays_are_copied_to_new_instance() {
    let rule = RecurrenceRule {
        freq: RecurrenceFreq::Weekly,
        interval: 1,
        weekdays: Some(vec![1, 3, 5]),
        anchor_day: None,
        end_date: None,
        max_occurrences: None,
    };
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-21".to_string());
            task.recurrence = Some(rule.clone());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 21)).expect("outcome");
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-23"));
    let generated = &outcome.data.tasks[0];
    let weekdays = generated
        .recurrence
        .as_ref()
        .and_then(|rule| rule.weekdays.clone());
    assert_eq!(weekdays, Some(vec![1, 3, 5]));
}

// web test: "取消已完成循环待办不会生成或删除新实例"
#[test]
fn uncompleting_done_recurring_task_creates_nothing() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.recurrence = Some(plain_daily());
            task.done = true;
            task.completed_at = Some(super::helpers::ts(2026, 12, 22, 9, 0));
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert!(!outcome.completed);
    assert_eq!(outcome.generated_task_id, None);
    assert!(!outcome.recurrence_ended);
    assert_eq!(outcome.data.tasks.len(), 1);
    assert!(!find_task(&outcome.data, "t1").done);
}
