//! Drag-and-drop updates to priority, list, and due fields.

use super::with_tasks;
use crate::logic::recurrence::{RecurrenceRule, with_recurrence_anchor};
use crate::logic::workspace_data::{AppData, Task, TaskPriority};
use crate::logic::workspace_view::TaskGroupDropUpdate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGroupDropOutcome {
    pub data: AppData,
    pub task_id: String,
    pub task_title: String,
    pub update: TaskGroupDropUpdate,
    pub previous_priority: TaskPriority,
    pub previous_list_id: String,
    pub previous_due_date: Option<String>,
    pub previous_due_time: Option<String>,
    pub previous_recurrence: Option<RecurrenceRule>,
    pub next_due_date: Option<String>,
    pub next_due_time: Option<String>,
    pub next_priority: Option<TaskPriority>,
    pub next_list_id: Option<String>,
    pub updated_priority: bool,
    pub updated_list: bool,
    pub updated_due: bool,
}

fn truthy_date(date: &Option<String>) -> bool {
    date.as_deref().is_some_and(|value| !value.is_empty())
}

pub fn apply_task_group_drop(
    data: &AppData,
    task_id: &str,
    update: &TaskGroupDropUpdate,
) -> Option<TaskGroupDropOutcome> {
    let target = data.tasks.iter().find(|task| task.id == task_id)?;

    let previous_priority = target.priority;
    let previous_list_id = target.list_id.clone();
    let previous_due_date = target.due_date.clone();
    let previous_due_time = target.due_time.clone();
    let previous_recurrence = target.recurrence.clone();

    let next_due_date = match &update.due_date {
        Some(value) => value.clone(),
        None => target.due_date.clone(),
    };
    let has_due_time_update = update.due_time.is_some();
    let next_due_time = match &update.due_time {
        Some(value) => value.clone(),
        None => target.due_time.clone(),
    };

    let updated_priority = update
        .priority
        .is_some_and(|priority| target.priority != priority);
    let updated_list = update
        .list_id
        .as_deref()
        .is_some_and(|list_id| target.list_id != list_id);
    let updated_due_date = update.due_date.is_some() && next_due_date != target.due_date;
    let updated_due_time =
        has_due_time_update && next_due_date.is_some() && next_due_time != target.due_time;
    let updated_due = updated_due_date || updated_due_time;

    if !updated_priority && !updated_list && !updated_due {
        return None;
    }

    let tasks: Vec<Task> = data
        .tasks
        .iter()
        .map(|task| {
            if task.id != task_id {
                return task.clone();
            }
            let mut next_task = task.clone();
            if updated_priority && let Some(priority) = update.priority {
                next_task.priority = priority;
            }
            if updated_list && let Some(list_id) = &update.list_id {
                next_task.list_id = list_id.clone();
            }
            if updated_due {
                let mut recurrence = next_task.recurrence.clone();
                if !truthy_date(&next_due_date) {
                    recurrence = None;
                } else if recurrence.is_some() && next_due_date != task.due_date {
                    recurrence = with_recurrence_anchor(
                        recurrence.as_ref(),
                        next_due_date.as_deref().unwrap_or(""),
                        None,
                    )
                    .expect("valid recurrence rule and due date");
                }
                next_task.due_date = next_due_date.clone();
                next_task.due_time = if truthy_date(&next_due_date) {
                    next_due_time.clone()
                } else {
                    None
                };
                next_task.recurrence = recurrence;
            }
            next_task
        })
        .collect();

    Some(TaskGroupDropOutcome {
        data: with_tasks(data, tasks),
        task_id: task_id.to_string(),
        task_title: target.title.clone(),
        update: update.clone(),
        previous_priority,
        previous_list_id,
        previous_due_date,
        previous_due_time,
        previous_recurrence,
        next_due_date,
        next_due_time,
        next_priority: update.priority,
        next_list_id: update.list_id.clone(),
        updated_priority,
        updated_list,
        updated_due,
    })
}

pub fn undo_task_group_drop(data: &AppData, outcome: &TaskGroupDropOutcome) -> AppData {
    let tasks: Vec<Task> = data
        .tasks
        .iter()
        .map(|task| {
            if task.id != outcome.task_id {
                return task.clone();
            }
            let mut restored = task.clone();
            if outcome.updated_priority
                && let Some(priority) = outcome.update.priority
                && task.priority == priority
            {
                restored.priority = outcome.previous_priority;
            }
            if outcome.updated_list
                && let Some(list_id) = &outcome.update.list_id
                && task.list_id == *list_id
            {
                restored.list_id = outcome.previous_list_id.clone();
            }
            let expected_time = if truthy_date(&outcome.next_due_date) {
                outcome.next_due_time.clone()
            } else {
                None
            };
            if outcome.updated_due
                && task.due_date == outcome.next_due_date
                && task.due_time == expected_time
            {
                restored.due_date = outcome.previous_due_date.clone();
                restored.due_time = outcome.previous_due_time.clone();
                restored.recurrence = outcome.previous_recurrence.clone();
            }
            restored
        })
        .collect();
    with_tasks(data, tasks)
}
