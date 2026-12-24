//! Field, due-date, recurrence, and subtask edits for existing tasks.

use super::with_tasks;
use crate::logic::limits::{MAX_TASK_DESCRIPTION_CHARS, MAX_TASK_TITLE_CHARS, clamp_chars};
use crate::logic::recurrence::{RecurrenceRule, with_recurrence_anchor};
use crate::logic::workspace_data::{AppData, Subtask, Task, TaskDraft, TaskPriority};

fn map_task(data: &AppData, task_id: &str, apply: impl FnOnce(&mut Task)) -> Option<AppData> {
    let index = data.tasks.iter().position(|task| task.id == task_id)?;
    let mut tasks = data.tasks.clone();
    apply(&mut tasks[index]);
    Some(AppData {
        lists: data.lists.clone(),
        tasks,
    })
}

/// Applies a complete draft from the edit dialog while preserving subtasks and lifecycle fields.
pub fn edit_task(data: &AppData, task_id: &str, draft: TaskDraft) -> Option<AppData> {
    let due_date = draft.due_date.filter(|value| !value.is_empty());
    let due_time = due_date
        .as_ref()
        .and_then(|_| draft.due_time.filter(|value| !value.is_empty()));
    let title = clamp_chars(&draft.title, MAX_TASK_TITLE_CHARS);
    let description = clamp_chars(&draft.description, MAX_TASK_DESCRIPTION_CHARS);
    map_task(data, task_id, move |task| {
        task.title = title;
        task.description = description;
        task.list_id = draft.list_id;
        task.due_date = due_date;
        task.due_time = due_time;
        task.priority = draft.priority;
        task.recurrence = draft.recurrence;
    })
}

/// Permanently removes a task; returns `None` when the id does not exist.
pub fn delete_task(data: &AppData, task_id: &str) -> Option<AppData> {
    if !data.tasks.iter().any(|task| task.id == task_id) {
        return None;
    }
    let tasks = data
        .tasks
        .iter()
        .filter(|task| task.id != task_id)
        .cloned()
        .collect();
    Some(with_tasks(data, tasks))
}

pub fn set_task_title(data: &AppData, task_id: &str, title: &str) -> Option<AppData> {
    let title = clamp_chars(title, MAX_TASK_TITLE_CHARS);
    map_task(data, task_id, move |task| task.title = title)
}

pub fn set_task_description(data: &AppData, task_id: &str, description: &str) -> Option<AppData> {
    let description = clamp_chars(description, MAX_TASK_DESCRIPTION_CHARS);
    map_task(data, task_id, move |task| task.description = description)
}

pub fn set_task_list(data: &AppData, task_id: &str, list_id: &str) -> Option<AppData> {
    map_task(data, task_id, |task| task.list_id = list_id.to_string())
}

pub fn set_task_priority(data: &AppData, task_id: &str, priority: TaskPriority) -> Option<AppData> {
    map_task(data, task_id, |task| task.priority = priority)
}

pub fn set_task_due(
    data: &AppData,
    task_id: &str,
    due_date: Option<&str>,
    due_time: Option<&str>,
) -> Option<AppData> {
    let due_date = due_date
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let due_time = due_date
        .as_ref()
        .and_then(|_| due_time.filter(|value| !value.is_empty()))
        .map(str::to_owned);
    map_task(data, task_id, move |task| {
        let next_recurrence = match task.recurrence.as_ref() {
            None => None,
            Some(rule) if due_date.is_none() => {
                let _ = rule;
                None
            }
            Some(_) if due_date == task.due_date => task.recurrence.clone(),
            Some(rule) => {
                let next_date = due_date.as_deref().unwrap_or_default();
                with_recurrence_anchor(Some(rule), next_date, None)
                    .ok()
                    .flatten()
                    .or_else(|| task.recurrence.clone())
            }
        };
        task.due_date = due_date.clone();
        task.due_time = due_time.clone();
        task.recurrence = next_recurrence;
    })
}

pub fn set_task_recurrence(
    data: &AppData,
    task_id: &str,
    rule: Option<RecurrenceRule>,
    today: &str,
) -> Option<AppData> {
    let Some(rule) = rule else {
        return map_task(data, task_id, |task| task.recurrence = None);
    };
    let index = data.tasks.iter().position(|task| task.id == task_id)?;
    let mut tasks = data.tasks.clone();
    let task = &mut tasks[index];
    let had_due_date = task
        .due_date
        .as_deref()
        .is_some_and(|value| !value.is_empty());
    let due_date = if had_due_date {
        task.due_date.clone().unwrap_or_else(|| today.to_string())
    } else {
        today.to_string()
    };
    let anchored = with_recurrence_anchor(Some(&rule), &due_date, task.recurrence.as_ref())
        .ok()
        .flatten()?;
    task.due_date = Some(due_date);
    if !had_due_date {
        task.due_time = None;
    }
    task.recurrence = Some(anchored);
    Some(AppData {
        lists: data.lists.clone(),
        tasks,
    })
}

pub fn set_task_completed_at(data: &AppData, task_id: &str, completed_at: i64) -> Option<AppData> {
    map_task(data, task_id, |task| {
        task.completed_at = Some(completed_at);
    })
}

pub fn add_subtask(data: &AppData, task_id: &str, subtask: Subtask) -> Option<AppData> {
    map_task(data, task_id, |task| task.subtasks.push(subtask))
}

pub fn toggle_subtask(data: &AppData, task_id: &str, subtask_id: &str) -> Option<AppData> {
    map_task(data, task_id, |task| {
        if let Some(subtask) = task.subtasks.iter_mut().find(|item| item.id == subtask_id) {
            subtask.done = !subtask.done;
        }
    })
}

pub fn delete_subtask(data: &AppData, task_id: &str, subtask_id: &str) -> Option<AppData> {
    map_task(data, task_id, |task| {
        task.subtasks.retain(|item| item.id != subtask_id);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
    use crate::logic::workspace_data::{ListIconKey, ListMeta, Subtask};

    fn sample_task() -> Task {
        Task {
            id: "task-1".to_string(),
            title: "Old title".to_string(),
            description: "Old description".to_string(),
            list_id: "work".to_string(),
            due_date: Some("2026-01-02".to_string()),
            due_time: Some("09:00".to_string()),
            priority: TaskPriority::P3,
            subtasks: vec![Subtask {
                id: "sub-1".to_string(),
                title: "Keep me".to_string(),
                done: true,
            }],
            recurrence: None,
            recurrence_index: Some(2),
            series_id: Some("series-1".to_string()),
            done: true,
            completed_at: Some(42),
            created_at: 7,
        }
    }

    fn sample_data() -> AppData {
        AppData {
            lists: vec![ListMeta {
                id: "work".to_string(),
                name: "Work".to_string(),
                icon: ListIconKey::Briefcase,
            }],
            tasks: vec![sample_task()],
        }
    }

    #[test]
    fn edit_task_replaces_draft_fields_and_preserves_lifecycle() {
        let data = sample_data();
        let recurrence = RecurrenceRule::simple(RecurrenceFreq::Weekly, 2);
        let next = edit_task(
            &data,
            "task-1",
            TaskDraft {
                title: "New title".to_string(),
                description: "New description".to_string(),
                list_id: "work".to_string(),
                due_date: Some("2026-02-01".to_string()),
                due_time: Some("10:30".to_string()),
                priority: TaskPriority::P1,
                recurrence: Some(recurrence.clone()),
            },
        )
        .expect("task exists");
        let task = &next.tasks[0];
        assert_eq!(task.title, "New title");
        assert_eq!(task.description, "New description");
        assert_eq!(task.due_date.as_deref(), Some("2026-02-01"));
        assert_eq!(task.due_time.as_deref(), Some("10:30"));
        assert_eq!(task.priority, TaskPriority::P1);
        assert_eq!(task.recurrence, Some(recurrence));
        assert_eq!(task.subtasks, sample_task().subtasks);
        assert_eq!(task.recurrence_index, Some(2));
        assert_eq!(task.series_id.as_deref(), Some("series-1"));
        assert!(task.done);
        assert_eq!(task.completed_at, Some(42));
        assert_eq!(task.created_at, 7);
    }

    #[test]
    fn edit_task_drops_time_without_due_date_and_returns_none_for_unknown_id() {
        let data = sample_data();
        let next = edit_task(
            &data,
            "task-1",
            TaskDraft {
                title: "No date".to_string(),
                description: String::new(),
                list_id: "work".to_string(),
                due_date: None,
                due_time: Some("11:00".to_string()),
                priority: TaskPriority::P4,
                recurrence: None,
            },
        )
        .expect("task exists");
        assert_eq!(next.tasks[0].due_date, None);
        assert_eq!(next.tasks[0].due_time, None);
        assert!(
            edit_task(
                &data,
                "missing",
                TaskDraft {
                    title: "X".to_string(),
                    description: String::new(),
                    list_id: "work".to_string(),
                    due_date: None,
                    due_time: None,
                    priority: TaskPriority::P4,
                    recurrence: None,
                }
            )
            .is_none()
        );
    }

    #[test]
    fn delete_task_removes_only_the_target() {
        let data = sample_data();
        let next = delete_task(&data, "task-1").expect("task exists");
        assert!(next.tasks.is_empty());
        assert_eq!(next.lists, data.lists);
        assert!(delete_task(&data, "missing").is_none());
    }
}
