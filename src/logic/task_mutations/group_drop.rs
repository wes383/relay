//! Drag-and-drop updates to priority, list, and due fields.

use crate::logic::recurrence::with_recurrence_anchor;
use crate::logic::workspace_data::{AppData, TaskPriority};
use crate::logic::workspace_view::TaskGroupDropUpdate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGroupDropChange {
    pub task_id: String,
    pub task_title: String,
    pub update: TaskGroupDropUpdate,
    pub previous_priority: TaskPriority,
    pub previous_list_id: String,
    pub previous_due_date: Option<String>,
    pub previous_due_time: Option<String>,
    pub previous_recurrence: Option<crate::logic::recurrence::RecurrenceRule>,
    pub next_due_date: Option<String>,
    pub next_due_time: Option<String>,
    pub next_priority: Option<TaskPriority>,
    pub next_list_id: Option<String>,
    pub updated_priority: bool,
    pub updated_list: bool,
    pub updated_due: bool,
}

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
    pub previous_recurrence: Option<crate::logic::recurrence::RecurrenceRule>,
    pub next_due_date: Option<String>,
    pub next_due_time: Option<String>,
    pub next_priority: Option<TaskPriority>,
    pub next_list_id: Option<String>,
    pub updated_priority: bool,
    pub updated_list: bool,
    pub updated_due: bool,
}

impl TaskGroupDropChange {
    fn with_data(self, data: AppData) -> TaskGroupDropOutcome {
        TaskGroupDropOutcome {
            data,
            task_id: self.task_id,
            task_title: self.task_title,
            update: self.update,
            previous_priority: self.previous_priority,
            previous_list_id: self.previous_list_id,
            previous_due_date: self.previous_due_date,
            previous_due_time: self.previous_due_time,
            previous_recurrence: self.previous_recurrence,
            next_due_date: self.next_due_date,
            next_due_time: self.next_due_time,
            next_priority: self.next_priority,
            next_list_id: self.next_list_id,
            updated_priority: self.updated_priority,
            updated_list: self.updated_list,
            updated_due: self.updated_due,
        }
    }
}

impl From<&TaskGroupDropOutcome> for TaskGroupDropChange {
    fn from(outcome: &TaskGroupDropOutcome) -> Self {
        Self {
            task_id: outcome.task_id.clone(),
            task_title: outcome.task_title.clone(),
            update: outcome.update.clone(),
            previous_priority: outcome.previous_priority,
            previous_list_id: outcome.previous_list_id.clone(),
            previous_due_date: outcome.previous_due_date.clone(),
            previous_due_time: outcome.previous_due_time.clone(),
            previous_recurrence: outcome.previous_recurrence.clone(),
            next_due_date: outcome.next_due_date.clone(),
            next_due_time: outcome.next_due_time.clone(),
            next_priority: outcome.next_priority,
            next_list_id: outcome.next_list_id.clone(),
            updated_priority: outcome.updated_priority,
            updated_list: outcome.updated_list,
            updated_due: outcome.updated_due,
        }
    }
}

fn truthy_date(date: &Option<String>) -> bool {
    date.as_deref().is_some_and(|value| !value.is_empty())
}

pub fn apply_task_group_drop_in_place(
    data: &mut AppData,
    task_id: &str,
    update: &TaskGroupDropUpdate,
) -> Option<TaskGroupDropChange> {
    let target = data.tasks.iter().find(|task| task.id == task_id)?;

    let previous_priority = target.priority;
    let previous_list_id = target.list_id.clone();
    let previous_due_date = target.due_date.clone();
    let previous_due_time = target.due_time.clone();
    let previous_recurrence = target.recurrence.clone();
    let task_title = target.title.clone();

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

    let next_task = data.tasks.iter_mut().find(|task| task.id == task_id)?;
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
        } else if recurrence.is_some() && next_due_date != next_task.due_date {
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

    Some(TaskGroupDropChange {
        task_id: task_id.to_string(),
        task_title,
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

pub fn undo_task_group_drop_in_place(data: &mut AppData, change: &TaskGroupDropChange) {
    let expected_time = if truthy_date(&change.next_due_date) {
        change.next_due_time.clone()
    } else {
        None
    };
    for task in data
        .tasks
        .iter_mut()
        .filter(|task| task.id == change.task_id)
    {
        if change.updated_priority
            && let Some(priority) = change.update.priority
            && task.priority == priority
        {
            task.priority = change.previous_priority;
        }
        if change.updated_list
            && let Some(list_id) = &change.update.list_id
            && task.list_id == *list_id
        {
            task.list_id = change.previous_list_id.clone();
        }
        if change.updated_due
            && task.due_date == change.next_due_date
            && task.due_time == expected_time
        {
            task.due_date = change.previous_due_date.clone();
            task.due_time = change.previous_due_time.clone();
            task.recurrence = change.previous_recurrence.clone();
        }
    }
}

pub fn apply_task_group_drop(
    data: &AppData,
    task_id: &str,
    update: &TaskGroupDropUpdate,
) -> Option<TaskGroupDropOutcome> {
    let mut next = data.clone();
    let change = apply_task_group_drop_in_place(&mut next, task_id, update)?;
    Some(change.with_data(next))
}

pub fn undo_task_group_drop(data: &AppData, outcome: &TaskGroupDropOutcome) -> AppData {
    let mut next = data.clone();
    undo_task_group_drop_in_place(&mut next, &TaskGroupDropChange::from(outcome));
    next
}
