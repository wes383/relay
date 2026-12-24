use super::helpers::{find_task, make_data, make_task, plain_daily};
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use crate::logic::task_mutations::{apply_task_group_drop, undo_task_group_drop};
use crate::logic::workspace_data::{AppData, Task, TaskPriority};
use crate::logic::workspace_view::TaskGroupDropUpdate;

// describe("applyTaskGroupDrop · 日期与循环")
// web test: "只改日期时保留原时间"
#[test]
fn changing_only_date_keeps_time() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-24".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert!(outcome.updated_due);
    assert_eq!(outcome.previous_due_date.as_deref(), Some("2026-12-22"));
    assert_eq!(outcome.previous_due_time.as_deref(), Some("09:00"));
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-24"));
    assert_eq!(outcome.next_due_time.as_deref(), Some("09:00"));
    let moved = find_task(&outcome.data, "t1");
    assert_eq!(moved.due_date.as_deref(), Some("2026-12-24"));
    assert_eq!(moved.due_time.as_deref(), Some("09:00"));
}

// web test: "只改时间也视为日期变更并可撤销"
#[test]
fn changing_only_time_counts_as_due_change_and_can_undo() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_time: Some(Some("11:00".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert!(outcome.updated_due);
    assert_eq!(outcome.next_due_date.as_deref(), Some("2026-12-22"));
    assert_eq!(outcome.next_due_time.as_deref(), Some("11:00"));
    assert_eq!(
        find_task(&outcome.data, "t1").due_time.as_deref(),
        Some("11:00")
    );

    let undone = undo_task_group_drop(&outcome.data, &outcome);
    assert_eq!(find_task(&undone, "t1").due_time.as_deref(), Some("09:00"));
    assert_eq!(
        find_task(&undone, "t1").due_date.as_deref(),
        Some("2026-12-22")
    );
}

// web test: "拖入未安排：清空日期、时间与循环规则，撤销后完整恢复"
#[test]
fn drop_to_unscheduled_clears_due_and_recurrence_and_undo_restores() {
    let recurrence = plain_daily();
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
            task.recurrence = Some(recurrence.clone());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(None),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert!(outcome.updated_due);
    assert_eq!(outcome.previous_recurrence, Some(recurrence.clone()));
    let cleared = find_task(&outcome.data, "t1");
    assert_eq!(cleared.due_date, None);
    assert_eq!(cleared.due_time, None);
    assert_eq!(cleared.recurrence, None);

    let undone = undo_task_group_drop(&outcome.data, &outcome);
    let restored = find_task(&undone, "t1");
    assert_eq!(restored.due_date.as_deref(), Some("2026-12-22"));
    assert_eq!(restored.due_time.as_deref(), Some("09:00"));
    assert_eq!(restored.recurrence, Some(recurrence));
}

// web test: "修改日期时为每月循环补上新的日期锚点"
#[test]
fn changing_date_sets_monthly_anchor_day() {
    let recurrence = RecurrenceRule::simple(RecurrenceFreq::Monthly, 1);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-10".to_string());
            task.recurrence = Some(recurrence.clone());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-28".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    let moved = find_task(&outcome.data, "t1");
    let moved_recurrence = moved.recurrence.as_ref().expect("recurrence");
    assert_eq!(moved_recurrence.freq, RecurrenceFreq::Monthly);
    assert_eq!(moved_recurrence.anchor_day, Some(28));

    let undone = undo_task_group_drop(&outcome.data, &outcome);
    let restored = find_task(&undone, "t1");
    assert_eq!(restored.due_date.as_deref(), Some("2026-12-10"));
    assert_eq!(restored.recurrence, Some(recurrence));
    assert_eq!(
        restored
            .recurrence
            .as_ref()
            .and_then(|rule| rule.anchor_day),
        None
    );
}

// web test: "已有的循环锚点在修改日期后保持不变"
#[test]
fn existing_anchor_day_stays_unchanged() {
    let mut recurrence = RecurrenceRule::simple(RecurrenceFreq::Monthly, 1);
    recurrence.anchor_day = Some(30);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-11-30".to_string());
            task.recurrence = Some(recurrence);
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-28".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    let moved = find_task(&outcome.data, "t1");
    assert_eq!(
        moved.recurrence.as_ref().and_then(|rule| rule.anchor_day),
        Some(30)
    );
}

// web test: "非循环待办改日期不会凭空生成循环规则"
#[test]
fn non_recurring_task_date_change_creates_no_rule() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-25".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert_eq!(find_task(&outcome.data, "t1").recurrence, None);
}

// web test: "撤销日期拖拽时如果日期已被再次修改则保持不变"
#[test]
fn undo_due_drop_keeps_later_date_modification() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-24".to_string())),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    let modified = AppData {
        lists: outcome.data.lists.clone(),
        tasks: outcome
            .data
            .tasks
            .iter()
            .map(|task| {
                if task.id == "t1" {
                    let mut next = task.clone();
                    next.due_date = Some("2026-12-26".to_string());
                    next
                } else {
                    task.clone()
                }
            })
            .collect::<Vec<Task>>(),
    };
    let undone = undo_task_group_drop(&modified, &outcome);
    assert_eq!(
        find_task(&undone, "t1").due_date.as_deref(),
        Some("2026-12-26")
    );
}

// web test: "原数据不会被修改"
#[test]
fn apply_drop_does_not_mutate_input() {
    let task = make_task("t1", |task| {
        task.due_date = Some("2026-12-22".to_string());
        task.due_time = Some("09:00".to_string());
        task.recurrence = Some(plain_daily());
    });
    let data = make_data(vec![task.clone()], vec![]);
    let update = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-23".to_string())),
        priority: Some(TaskPriority::P1),
        ..Default::default()
    };
    assert!(apply_task_group_drop(&data, "t1", &update).is_some());
    assert_eq!(task.due_date.as_deref(), Some("2026-12-22"));
    assert_eq!(task.due_time.as_deref(), Some("09:00"));
    assert_eq!(task.priority, TaskPriority::P4);
    assert_eq!(
        task.recurrence.as_ref().map(|rule| rule.freq),
        Some(RecurrenceFreq::Daily)
    );
}
