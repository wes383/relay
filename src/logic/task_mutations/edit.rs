//! Field, due-date, recurrence, and subtask edits for existing tasks.

use super::edit_in_place::{
    add_subtask_in_place, delete_subtask_in_place, delete_task_in_place, edit_task_in_place,
    set_task_completed_at_in_place, set_task_description_in_place, set_task_due_in_place,
    set_task_list_in_place, set_task_priority_in_place, set_task_recurrence_in_place,
    set_task_reminder_in_place, set_task_title_in_place, toggle_subtask_in_place,
};
use crate::logic::recurrence::RecurrenceRule;
#[cfg(test)]
use crate::logic::workspace_data::Task;
use crate::logic::workspace_data::{AppData, Subtask, TaskDraft, TaskPriority};

/// Applies a complete draft from the edit dialog while preserving subtasks and lifecycle fields.
pub fn edit_task(data: &AppData, task_id: &str, draft: TaskDraft) -> Option<AppData> {
    let mut next = data.clone();
    edit_task_in_place(&mut next, task_id, draft).then_some(next)
}

/// Permanently removes a task; returns `None` when the id does not exist.
pub fn delete_task(data: &AppData, task_id: &str) -> Option<AppData> {
    let mut next = data.clone();
    delete_task_in_place(&mut next, task_id).then_some(next)
}

pub fn set_task_title(data: &AppData, task_id: &str, title: &str) -> Option<AppData> {
    let mut next = data.clone();
    set_task_title_in_place(&mut next, task_id, title).then_some(next)
}

pub fn set_task_description(data: &AppData, task_id: &str, description: &str) -> Option<AppData> {
    let mut next = data.clone();
    set_task_description_in_place(&mut next, task_id, description).then_some(next)
}

pub fn set_task_list(data: &AppData, task_id: &str, list_id: &str) -> Option<AppData> {
    let mut next = data.clone();
    set_task_list_in_place(&mut next, task_id, list_id).then_some(next)
}

pub fn set_task_priority(data: &AppData, task_id: &str, priority: TaskPriority) -> Option<AppData> {
    let mut next = data.clone();
    set_task_priority_in_place(&mut next, task_id, priority).then_some(next)
}

pub fn set_task_due(
    data: &AppData,
    task_id: &str,
    due_date: Option<&str>,
    due_time: Option<&str>,
) -> Option<AppData> {
    let mut next = data.clone();
    set_task_due_in_place(&mut next, task_id, due_date, due_time).then_some(next)
}

pub fn set_task_recurrence(
    data: &AppData,
    task_id: &str,
    rule: Option<RecurrenceRule>,
    today: &str,
) -> Option<AppData> {
    let mut next = data.clone();
    set_task_recurrence_in_place(&mut next, task_id, rule, today).then_some(next)
}

pub fn set_task_reminder(
    data: &AppData,
    task_id: &str,
    lead_minutes: Option<u32>,
) -> Option<AppData> {
    let mut next = data.clone();
    set_task_reminder_in_place(&mut next, task_id, lead_minutes).then_some(next)
}

pub fn set_task_completed_at(data: &AppData, task_id: &str, completed_at: i64) -> Option<AppData> {
    let mut next = data.clone();
    set_task_completed_at_in_place(&mut next, task_id, completed_at).then_some(next)
}

pub fn add_subtask(data: &AppData, task_id: &str, subtask: Subtask) -> Option<AppData> {
    let mut next = data.clone();
    add_subtask_in_place(&mut next, task_id, subtask).then_some(next)
}

pub fn toggle_subtask(data: &AppData, task_id: &str, subtask_id: &str) -> Option<AppData> {
    let mut next = data.clone();
    toggle_subtask_in_place(&mut next, task_id, subtask_id).then_some(next)
}

pub fn delete_subtask(data: &AppData, task_id: &str, subtask_id: &str) -> Option<AppData> {
    let mut next = data.clone();
    delete_subtask_in_place(&mut next, task_id, subtask_id).then_some(next)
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
            reminder_lead_minutes: None,
            reminder_fired_key: None,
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
                reminder_lead_minutes: None,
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
                reminder_lead_minutes: None,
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
                    reminder_lead_minutes: None,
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
