use crate::logic::task_search::search_tasks;
use crate::logic::workspace_data::Task;

const TASKS: [(&str, &str); 3] = [
    ("Write release notes", "Draft summary for v2"),
    ("Review pull request", "Check search overlay"),
    ("Buy groceries", "Milk and bread"),
];

fn tasks() -> Vec<Task> {
    TASKS
        .iter()
        .enumerate()
        .map(|(index, (title, description))| Task {
            id: format!("t{index}"),
            title: (*title).to_string(),
            description: (*description).to_string(),
            list_id: "work".to_string(),
            due_date: None,
            due_time: None,
            priority: crate::logic::workspace_data::TaskPriority::P2,
            subtasks: Vec::new(),
            recurrence: None,
            recurrence_index: None,
            series_id: None,
            done: false,
            completed_at: None,
            created_at: 0,
        })
        .collect()
}

#[test]
fn empty_query_returns_all_tasks_in_order() {
    let tasks = tasks();
    let results = search_tasks(&tasks, "   ");
    let ids: Vec<&str> = results.iter().map(|task| task.id.as_str()).collect();
    assert_eq!(ids, ["t0", "t1", "t2"]);
}

#[test]
fn matches_title_and_description_case_insensitively() {
    let tasks = tasks();
    let by_title = search_tasks(&tasks, "WRITE");
    assert_eq!(by_title.len(), 1);
    assert_eq!(by_title[0].id, "t0");
    let by_description = search_tasks(&tasks, "overlay");
    assert_eq!(by_description.len(), 1);
    assert_eq!(by_description[0].id, "t1");
}

#[test]
fn requires_all_whitespace_terms_across_title_or_description() {
    let tasks = tasks();
    let results = search_tasks(&tasks, "review search");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "t1");
    assert!(search_tasks(&tasks, "review milk").is_empty());
}

#[test]
fn returns_empty_when_nothing_matches() {
    let tasks = tasks();
    assert!(search_tasks(&tasks, "missing").is_empty());
}
