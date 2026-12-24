use super::helpers::{find_task, make_data, make_task};
use crate::logic::task_mutations::{apply_task_group_drop, undo_task_group_drop};
use crate::logic::workspace_data::{AppData, Task, TaskPriority};
use crate::logic::workspace_view::TaskGroupDropUpdate;

// describe("applyTaskGroupDrop · 优先级与清单")
// web test: "未知 id 或没有实际变化时返回 null"
#[test]
fn unknown_id_or_no_effective_change_returns_none() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.priority = TaskPriority::P4;
            task.list_id = "work".to_string();
            task.due_date = Some("2026-12-22".to_string());
        })],
        vec![],
    );
    let missing = TaskGroupDropUpdate {
        priority: Some(TaskPriority::P1),
        ..Default::default()
    };
    assert_eq!(apply_task_group_drop(&data, "missing", &missing), None);
    assert_eq!(
        apply_task_group_drop(&data, "t1", &TaskGroupDropUpdate::default()),
        None
    );
    let same_priority = TaskGroupDropUpdate {
        priority: Some(TaskPriority::P4),
        ..Default::default()
    };
    assert_eq!(apply_task_group_drop(&data, "t1", &same_priority), None);
    let same_list = TaskGroupDropUpdate {
        list_id: Some("work".to_string()),
        ..Default::default()
    };
    assert_eq!(apply_task_group_drop(&data, "t1", &same_list), None);
    let same_due = TaskGroupDropUpdate {
        due_date: Some(Some("2026-12-22".to_string())),
        ..Default::default()
    };
    assert_eq!(apply_task_group_drop(&data, "t1", &same_due), None);
}

// web test: "修改优先级并撤销"
#[test]
fn change_priority_and_undo() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.title = "任务一".to_string();
            task.priority = TaskPriority::P4;
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        priority: Some(TaskPriority::P2),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert_eq!(outcome.task_title, "任务一");
    assert!(outcome.updated_priority);
    assert!(!outcome.updated_list);
    assert!(!outcome.updated_due);
    assert_eq!(outcome.previous_priority, TaskPriority::P4);
    assert_eq!(outcome.next_priority, Some(TaskPriority::P2));
    assert_eq!(find_task(&outcome.data, "t1").priority, TaskPriority::P2);
    assert_eq!(find_task(&data, "t1").priority, TaskPriority::P4);

    let undone = undo_task_group_drop(&outcome.data, &outcome);
    assert_eq!(find_task(&undone, "t1").priority, TaskPriority::P4);
}

// web test: "撤销优先级时如果已被再次修改则保持不变"
#[test]
fn undo_priority_keeps_later_modification() {
    let data = make_data(
        vec![make_task("t1", |task| task.priority = TaskPriority::P4)],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        priority: Some(TaskPriority::P2),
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
                    next.priority = TaskPriority::P3;
                    next
                } else {
                    task.clone()
                }
            })
            .collect::<Vec<Task>>(),
    };
    let undone = undo_task_group_drop(&modified, &outcome);
    assert_eq!(find_task(&undone, "t1").priority, TaskPriority::P3);
}

// web test: "移动清单并撤销"
#[test]
fn move_list_and_undo() {
    let data = make_data(
        vec![make_task("t1", |task| task.list_id = "work".to_string())],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        list_id: Some("life".to_string()),
        ..Default::default()
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert!(outcome.updated_list);
    assert!(!outcome.updated_priority);
    assert!(!outcome.updated_due);
    assert_eq!(outcome.previous_list_id, "work");
    assert_eq!(outcome.next_list_id.as_deref(), Some("life"));
    assert_eq!(find_task(&outcome.data, "t1").list_id, "life");
    let undone = undo_task_group_drop(&outcome.data, &outcome);
    assert_eq!(find_task(&undone, "t1").list_id, "work");
}

// web test: "同时修改优先级、清单与日期后一起撤销"
#[test]
fn change_priority_list_and_due_together_and_undo() {
    let data = make_data(
        vec![make_task("t1", |task| {
            task.priority = TaskPriority::P4;
            task.list_id = "work".to_string();
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
        })],
        vec![],
    );
    let update = TaskGroupDropUpdate {
        priority: Some(TaskPriority::P1),
        list_id: Some("life".to_string()),
        due_date: Some(Some("2026-12-24".to_string())),
        due_time: Some(Some("14:30".to_string())),
    };
    let outcome = apply_task_group_drop(&data, "t1", &update).expect("outcome");
    assert!(outcome.updated_priority);
    assert!(outcome.updated_list);
    assert!(outcome.updated_due);
    let moved = find_task(&outcome.data, "t1");
    assert_eq!(moved.priority, TaskPriority::P1);
    assert_eq!(moved.list_id, "life");
    assert_eq!(moved.due_date.as_deref(), Some("2026-12-24"));
    assert_eq!(moved.due_time.as_deref(), Some("14:30"));

    let undone = undo_task_group_drop(&outcome.data, &outcome);
    let restored = find_task(&undone, "t1");
    assert_eq!(restored.priority, TaskPriority::P4);
    assert_eq!(restored.list_id, "work");
    assert_eq!(restored.due_date.as_deref(), Some("2026-12-22"));
    assert_eq!(restored.due_time.as_deref(), Some("09:00"));
}
