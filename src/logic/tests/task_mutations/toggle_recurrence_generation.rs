use super::helpers::{find_task, make_data, make_task, plain_daily, today_ts, ts};
use crate::logic::task_mutations::{toggle_task_in_data, undo_task_toggle};
use crate::logic::workspace_data::{Subtask, TaskPriority};

// describe("toggleTaskInData · 循环待办")
// web test: "完成循环待办会生成下一次实例并共享 seriesId"
#[test]
fn completing_recurring_task_generates_next_instance_with_shared_series() {
    let now = today_ts(2026, 12, 22);
    let rule = plain_daily();
    let data = make_data(
        vec![make_task("t1", |task| {
            task.title = "每日拉伸".to_string();
            task.description = "15 分钟".to_string();
            task.list_id = "health".to_string();
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
            task.priority = TaskPriority::P2;
            task.recurrence = Some(rule.clone());
            task.subtasks = vec![
                Subtask {
                    id: "s1".to_string(),
                    title: "热身".to_string(),
                    done: true,
                },
                Subtask {
                    id: "s2".to_string(),
                    title: "拉伸".to_string(),
                    done: false,
                },
            ];
        })],
        vec![],
    );

    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    assert!(outcome.completed);
    assert!(!outcome.recurrence_ended);
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-23"));
    assert!(outcome.generated_task_id.is_some());
    assert_eq!(outcome.previous_series_id, None);
    assert_eq!(outcome.data.tasks.len(), 2);

    let generated = &outcome.data.tasks[0];
    assert_eq!(Some(&generated.id), outcome.generated_task_id.as_ref());
    assert_eq!(generated.title, "每日拉伸");
    assert_eq!(generated.description, "15 分钟");
    assert_eq!(generated.list_id, "health");
    assert_eq!(generated.due_date.as_deref(), Some("2026-12-23"));
    assert_eq!(generated.due_time.as_deref(), Some("09:00"));
    assert_eq!(generated.priority, TaskPriority::P2);
    assert!(!generated.done);
    assert_eq!(generated.completed_at, None);
    assert_eq!(generated.created_at, now);
    assert_eq!(generated.recurrence_index, Some(2));
    assert_eq!(generated.recurrence.as_ref(), Some(&rule));
    assert!(generated.series_id.is_some());
    assert_eq!(generated.subtasks.len(), 2);
    let subtask_summaries: Vec<(&str, bool)> = generated
        .subtasks
        .iter()
        .map(|subtask| (subtask.title.as_str(), subtask.done))
        .collect();
    assert_eq!(subtask_summaries, vec![("热身", false), ("拉伸", false)]);
    assert_ne!(generated.subtasks[0].id, "s1");
    assert_ne!(generated.subtasks[1].id, "s2");

    let original = find_task(&outcome.data, "t1");
    assert!(original.done);
    assert_eq!(original.completed_at, Some(now));
    assert_eq!(original.series_id, generated.series_id);
    assert_eq!(original.recurrence_index, None);

    assert_eq!(data.tasks.len(), 1);
    assert!(!data.tasks[0].done);
}

// web test: "撤销完成循环待办：删除新实例并恢复原待办"
#[test]
fn undo_completing_recurring_task_removes_generated_instance() {
    let now = today_ts(2026, 12, 22);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.recurrence = Some(plain_daily());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    assert!(outcome.generated_task_id.is_some());

    let undone = undo_task_toggle(&outcome.data, &outcome, now + 3000);
    assert_eq!(undone.tasks.len(), 1);
    let restored = find_task(&undone, "t1");
    assert!(!restored.done);
    assert_eq!(restored.completed_at, None);
    assert_eq!(restored.series_id, None);
}

// web test: "完成后续实例沿用 seriesId 与递增 occurrenceIndex"
#[test]
fn completing_next_instance_reuses_series_and_increments_index() {
    let now = ts(2026, 12, 23, 8, 0);
    let data = make_data(
        vec![make_task("t2", |task| {
            task.due_date = Some("2026-12-23".to_string());
            task.recurrence = Some(plain_daily());
            task.recurrence_index = Some(2);
            task.series_id = Some("series-abc".to_string());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t2", now).expect("outcome");
    assert_eq!(outcome.previous_series_id.as_deref(), Some("series-abc"));
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-24"));
    let generated = &outcome.data.tasks[0];
    assert_eq!(generated.recurrence_index, Some(3));
    assert_eq!(generated.series_id.as_deref(), Some("series-abc"));
    assert_eq!(
        find_task(&outcome.data, "t2").series_id.as_deref(),
        Some("series-abc")
    );

    let undone = undo_task_toggle(&outcome.data, &outcome, now + 1000);
    assert_eq!(undone.tasks.len(), 1);
    let restored = find_task(&undone, "t2");
    assert_eq!(restored.series_id.as_deref(), Some("series-abc"));
    assert!(!restored.done);
    assert_eq!(restored.completed_at, None);
}

// web test: "提前完成：下一次从原截止日往后推"
#[test]
fn early_completion_advances_from_original_due_date() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-25".to_string());
            task.recurrence = Some(plain_daily());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(
        outcome.data.tasks[0].due_date.as_deref(),
        Some("2026-12-26")
    );
}

// web test: "逾期完成：下一次从完成日开始计算"
#[test]
fn overdue_completion_starts_from_completion_day() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-20".to_string());
            task.recurrence = Some(plain_daily());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-23"));
}

// web test: "没有截止日期的循环待办从完成日生成下一次"
#[test]
fn recurring_task_without_due_date_starts_from_completion_day() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = None;
            task.recurrence = Some(plain_daily());
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", today_ts(2026, 12, 22)).expect("outcome");
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-23"));
    assert_eq!(
        outcome.data.tasks[0].due_date.as_deref(),
        Some("2026-12-23")
    );
}
