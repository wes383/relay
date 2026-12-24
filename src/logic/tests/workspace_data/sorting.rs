use super::helpers::{task_with, ts};
use crate::logic::workspace_data::{SortKey, sort_done_tasks, sort_tasks};

fn ids(tasks: &[crate::logic::workspace_data::Task]) -> Vec<&str> {
    tasks.iter().map(|task| task.id.as_str()).collect()
}

// describe("排序")
// web test: "按到期时间：日期升序、同日有时间的在前、未安排排最后，不改动原数组"
#[test]
fn due_sort_orders_by_date_then_time_with_unscheduled_last_and_keeps_input() {
    let tasks = vec![
        task_with(|task| task.id = "none".to_string()),
        task_with(|task| {
            task.id = "late".to_string();
            task.due_date = Some("2026-12-23".to_string());
        }),
        task_with(|task| {
            task.id = "today-time".to_string();
            task.due_date = Some("2026-12-22".to_string());
            task.due_time = Some("09:00".to_string());
        }),
        task_with(|task| {
            task.id = "today-no-time".to_string();
            task.due_date = Some("2026-12-22".to_string());
        }),
        task_with(|task| {
            task.id = "overdue".to_string();
            task.due_date = Some("2026-12-21".to_string());
        }),
    ];

    let sorted = sort_tasks(&tasks, SortKey::Due);
    assert_eq!(
        ids(&sorted),
        vec!["overdue", "today-time", "today-no-time", "late", "none"]
    );
    assert_eq!(
        ids(&tasks),
        vec!["none", "late", "today-time", "today-no-time", "overdue"]
    );
}

// web test: "按创建时间：最新创建的在前"
#[test]
fn created_sort_puts_newest_first() {
    let tasks = vec![
        task_with(|task| {
            task.id = "old".to_string();
            task.created_at = ts(2026, 12, 1, 0, 0);
        }),
        task_with(|task| {
            task.id = "new".to_string();
            task.created_at = ts(2026, 12, 10, 0, 0);
        }),
        task_with(|task| {
            task.id = "mid".to_string();
            task.created_at = ts(2026, 12, 5, 0, 0);
        }),
    ];
    assert_eq!(
        ids(&sort_tasks(&tasks, SortKey::Created)),
        vec!["new", "mid", "old"]
    );
}

// web test: "按完成时间：最近完成的在前，缺失完成时间按 0 处理"
#[test]
fn completed_sort_puts_most_recent_first_and_treats_missing_as_zero() {
    let tasks = vec![
        task_with(|task| {
            task.id = "a".to_string();
            task.done = true;
            task.completed_at = Some(ts(2026, 12, 20, 10, 0));
        }),
        task_with(|task| {
            task.id = "b".to_string();
            task.done = true;
            task.completed_at = Some(ts(2026, 12, 21, 10, 0));
        }),
        task_with(|task| {
            task.id = "c".to_string();
            task.done = true;
        }),
    ];
    assert_eq!(
        ids(&sort_tasks(&tasks, SortKey::Completed)),
        vec!["b", "a", "c"]
    );
}

// web test: "按标题排序"
#[test]
fn title_sort_orders_alphabetically() {
    let tasks = vec![
        task_with(|task| {
            task.id = "b".to_string();
            task.title = "Beta".to_string();
        }),
        task_with(|task| {
            task.id = "c".to_string();
            task.title = "Gamma".to_string();
        }),
        task_with(|task| {
            task.id = "a".to_string();
            task.title = "Alpha".to_string();
        }),
    ];
    assert_eq!(
        ids(&sort_tasks(&tasks, SortKey::Title)),
        vec!["a", "b", "c"]
    );
}

// web test: "sortDoneTasks：按到期日降序，未安排排最后"
#[test]
fn done_tasks_sort_by_due_descending_and_fall_back_for_other_keys() {
    let tasks = vec![
        task_with(|task| task.id = "none".to_string()),
        task_with(|task| {
            task.id = "d20".to_string();
            task.due_date = Some("2026-12-20".to_string());
        }),
        task_with(|task| {
            task.id = "d22".to_string();
            task.due_date = Some("2026-12-22".to_string());
        }),
        task_with(|task| {
            task.id = "d21".to_string();
            task.due_date = Some("2026-12-21".to_string());
        }),
    ];

    assert_eq!(
        ids(&sort_done_tasks(&tasks, SortKey::Due)),
        vec!["d22", "d21", "d20", "none"]
    );
    assert_eq!(
        ids(&sort_done_tasks(&tasks, SortKey::Title)),
        vec!["none", "d20", "d22", "d21"]
    );
}
