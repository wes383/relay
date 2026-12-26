//! Task creation (from the create branch of `handleTaskSubmit` in `todo-workspace.tsx`).

use crate::logic::limits::{MAX_TASK_DESCRIPTION_CHARS, MAX_TASK_TITLE_CHARS, clamp_chars};
use crate::logic::reminder::clamp_reminder_lead_minutes;
use crate::logic::workspace_data::{AppData, Task, TaskDraft};

pub fn create_task_in_place(data: &mut AppData, id: String, draft: TaskDraft, now: i64) -> Task {
    let reminder_lead_minutes = draft
        .due_time
        .as_ref()
        .and(draft.reminder_lead_minutes)
        .map(clamp_reminder_lead_minutes);
    let task = Task {
        id,
        title: clamp_chars(&draft.title, MAX_TASK_TITLE_CHARS),
        description: clamp_chars(&draft.description, MAX_TASK_DESCRIPTION_CHARS),
        list_id: draft.list_id,
        due_date: draft.due_date,
        due_time: draft.due_time,
        reminder_lead_minutes,
        reminder_fired_key: None,
        priority: draft.priority,
        subtasks: Vec::new(),
        recurrence: draft.recurrence,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: now,
    };
    data.tasks.insert(0, task.clone());
    task
}

/// Prepends a newly created task with web-compatible defaults.
pub fn create_task(data: &AppData, id: String, draft: TaskDraft, now: i64) -> (AppData, Task) {
    let mut next = data.clone();
    let task = create_task_in_place(&mut next, id, draft, now);
    (next, task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::workspace_data::{ListIconKey, ListMeta, TaskPriority};

    fn sample_data() -> AppData {
        AppData {
            lists: vec![ListMeta {
                id: "work".to_string(),
                name: "Work".to_string(),
                icon: ListIconKey::Briefcase,
            }],
            tasks: Vec::new(),
        }
    }

    fn draft(title: &str) -> TaskDraft {
        TaskDraft {
            title: title.to_string(),
            description: String::new(),
            list_id: "work".to_string(),
            due_date: None,
            due_time: None,
            reminder_lead_minutes: None,
            priority: TaskPriority::P4,
            recurrence: None,
        }
    }

    #[test]
    fn create_task_prepends_with_open_defaults() {
        let data = sample_data();
        let (next, task) = create_task(
            &data,
            "task-1".to_string(),
            draft("First"),
            1_700_000_000_000,
        );
        assert_eq!(next.tasks.len(), 1);
        assert_eq!(next.tasks[0], task);
        assert_eq!(task.id, "task-1");
        assert_eq!(task.title, "First");
        assert!(!task.done);
        assert_eq!(task.completed_at, None);
        assert_eq!(task.created_at, 1_700_000_000_000);
        assert!(task.subtasks.is_empty());
        assert_eq!(task.recurrence_index, None);
        assert_eq!(task.series_id, None);
    }

    #[test]
    fn create_task_keeps_existing_tasks_after_the_new_one() {
        let data = sample_data();
        let (first, _) = create_task(&data, "task-1".to_string(), draft("First"), 1);
        let (second, _) = create_task(&first, "task-2".to_string(), draft("Second"), 2);
        let ids: Vec<&str> = second.tasks.iter().map(|task| task.id.as_str()).collect();
        assert_eq!(ids, vec!["task-2", "task-1"]);
    }
}
