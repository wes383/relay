use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{TaskPriority, create_initial_data};

// describe("createInitialData")
// web test: "包含 5 个清单"
#[test]
fn seed_data_has_five_lists() {
    let data = create_initial_data("2026-12-22", Locale::Zh);
    let names: Vec<&str> = data.lists.iter().map(|list| list.name.as_str()).collect();
    assert_eq!(names, vec!["学习", "生活", "健康", "工作", "灵感"]);
}

// web test: "包含 12 条待办：6 条未完成、6 条已完成"
#[test]
fn seed_data_has_twelve_tasks_split_evenly() {
    let data = create_initial_data("2026-12-22", Locale::Zh);
    assert_eq!(data.tasks.len(), 12);
    assert_eq!(data.tasks.iter().filter(|task| !task.done).count(), 6);
    let done: Vec<_> = data.tasks.iter().filter(|task| task.done).collect();
    assert_eq!(done.len(), 6);
    assert!(done.iter().all(|task| task.completed_at.is_some()));
}

// web test: "未完成待办分布：今天 3 条、接下来 3 条、没有逾期与未安排"
#[test]
fn seed_open_tasks_distribute_across_today_and_upcoming() {
    let today = "2026-12-22";
    let data = create_initial_data(today, Locale::Zh);
    let open: Vec<_> = data.tasks.iter().filter(|task| !task.done).collect();
    assert_eq!(
        open.iter()
            .filter(|task| task.due_date.as_deref() == Some(today))
            .count(),
        3
    );
    assert_eq!(
        open.iter()
            .filter(|task| task.due_date.as_deref().unwrap_or("") > today)
            .count(),
        3
    );
    assert_eq!(
        open.iter()
            .filter(|task| task.due_date.as_deref().unwrap_or("") < today)
            .count(),
        0
    );
    assert_eq!(
        open.iter()
            .filter(|task| task.due_date.as_deref().is_none_or(str::is_empty))
            .count(),
        0
    );
}

// web test: "首条待办带 5 个子任务（3 项已完成）"
#[test]
fn first_seed_task_has_five_subtasks_with_three_done() {
    let today = "2026-12-22";
    let data = create_initial_data(today, Locale::Zh);
    let first = &data.tasks[0];
    assert_eq!(first.title, "整理本周读书笔记并归档");
    assert_eq!(first.due_date.as_deref(), Some(today));
    assert_eq!(first.due_time.as_deref(), Some("18:00"));
    assert_eq!(first.priority, TaskPriority::P1);
    assert_eq!(first.subtasks.len(), 5);
    assert_eq!(
        first.subtasks.iter().filter(|subtask| subtask.done).count(),
        3
    );
}

// web test: "清单 id 与待办引用的 listId 一致"
#[test]
fn seed_tasks_reference_existing_lists() {
    use std::collections::HashSet;

    let data = create_initial_data("2026-12-22", Locale::Zh);
    let list_ids: HashSet<&str> = data.lists.iter().map(|list| list.id.as_str()).collect();
    assert!(
        data.tasks
            .iter()
            .all(|task| list_ids.contains(task.list_id.as_str()))
    );
}
