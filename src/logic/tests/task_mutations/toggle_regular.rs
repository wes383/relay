use super::helpers::{find_task, make_data, make_task, today_ts, ts};
use crate::logic::task_mutations::{toggle_task_in_data, undo_task_toggle};
use crate::logic::workspace_data::{AppData, Task};

// describe("toggleTaskInData · 普通待办")
// web test: "未知 id 返回 null"
#[test]
fn toggle_unknown_id_returns_none() {
    assert_eq!(
        toggle_task_in_data(
            &make_data(vec![], vec![]),
            "missing",
            today_ts(2026, 12, 22)
        ),
        None
    );
}

// web test: "标记完成：记录完成时间"
#[test]
fn toggle_complete_records_completion_time() {
    let now = today_ts(2026, 12, 22);
    let task = make_task("t1", |task| task.title = "写周报".to_string());
    let data = make_data(vec![task.clone()], vec![]);
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");

    assert_ne!(outcome.data, data);
    assert_eq!(outcome.task_id, "t1");
    assert_eq!(outcome.task_title, "写周报");
    assert!(outcome.completed);
    assert_eq!(outcome.completed_at, Some(now));
    assert_eq!(outcome.previous_completed_at, None);
    assert_eq!(outcome.previous_series_id, None);
    assert_eq!(outcome.generated_task_id, None);
    assert_eq!(outcome.next_due_date, None);
    assert!(!outcome.recurrence_ended);
    assert_eq!(outcome.data.tasks.len(), 1);
    let updated = find_task(&outcome.data, "t1");
    assert!(updated.done);
    assert_eq!(updated.completed_at, Some(now));
    assert!(!task.done, "原始数据不应被修改");
}

// web test: "恢复未完成，撤销后还原完成时间"
#[test]
fn toggle_restore_and_undo_restores_completion_time() {
    let previous = ts(2026, 12, 21, 18, 0);
    let now = today_ts(2026, 12, 22);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.done = true;
            task.completed_at = Some(previous);
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    assert!(!outcome.completed);
    assert_eq!(outcome.completed_at, None);
    assert_eq!(outcome.previous_completed_at, Some(previous));
    assert_eq!(outcome.generated_task_id, None);
    assert!(!find_task(&outcome.data, "t1").done);

    let undone = undo_task_toggle(&outcome.data, &outcome, now + 1000);
    let restored = find_task(&undone, "t1");
    assert!(restored.done);
    assert_eq!(restored.completed_at, Some(previous));
}

// web test: "撤销恢复未完成时缺少历史完成时间则使用当前时间"
#[test]
fn undo_restoring_completion_without_history_uses_now() {
    let now = today_ts(2026, 12, 22);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.done = true;
            task.completed_at = None;
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    assert!(!outcome.completed);
    assert_eq!(outcome.previous_completed_at, None);
    let undone = undo_task_toggle(&outcome.data, &outcome, now + 2000);
    assert!(find_task(&undone, "t1").done);
    assert_eq!(find_task(&undone, "t1").completed_at, Some(now + 2000));
}

// web test: "撤销完成时如果待办已被再次修改，不回滚原待办"
#[test]
fn undo_completion_keeps_later_modification() {
    let now = today_ts(2026, 12, 22);
    let data = make_data(vec![make_task("t1", |_| {})], vec![]);
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    let modified_now = ts(2026, 12, 22, 11, 0);
    let modified = AppData {
        lists: outcome.data.lists.clone(),
        tasks: outcome
            .data
            .tasks
            .iter()
            .map(|task| {
                if task.id == "t1" {
                    let mut next = task.clone();
                    next.completed_at = Some(modified_now);
                    next
                } else {
                    task.clone()
                }
            })
            .collect::<Vec<Task>>(),
    };
    let undone = undo_task_toggle(&modified, &outcome, now + 5000);
    assert!(find_task(&undone, "t1").done);
    assert_eq!(find_task(&undone, "t1").completed_at, Some(modified_now));
}

// web test: "撤销恢复未完成时如果待办已被重新标记完成，则保持不变"
#[test]
fn undo_restore_keeps_recompleted_task() {
    let previous = ts(2026, 12, 21, 18, 0);
    let now = today_ts(2026, 12, 22);
    let data = make_data(
        vec![make_task("t1", |task| {
            task.done = true;
            task.completed_at = Some(previous);
        })],
        vec![],
    );
    let outcome = toggle_task_in_data(&data, "t1", now).expect("outcome");
    let re_completed_at = ts(2026, 12, 22, 12, 0);
    let modified = AppData {
        lists: outcome.data.lists.clone(),
        tasks: outcome
            .data
            .tasks
            .iter()
            .map(|task| {
                if task.id == "t1" {
                    let mut next = task.clone();
                    next.done = true;
                    next.completed_at = Some(re_completed_at);
                    next
                } else {
                    task.clone()
                }
            })
            .collect::<Vec<Task>>(),
    };
    let undone = undo_task_toggle(&modified, &outcome, now + 5000);
    assert!(find_task(&undone, "t1").done);
    assert_eq!(find_task(&undone, "t1").completed_at, Some(re_completed_at));
}
