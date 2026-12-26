//! Completion toggling and undo for regular and recurring tasks.

use crate::logic::date_key::to_date_key_local;
use crate::logic::recurrence::get_next_occurrence;
use crate::logic::workspace_data::{AppData, Subtask, Task, new_id};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskToggleChange {
    pub task_id: String,
    pub task_title: String,
    pub completed: bool,
    pub completed_at: Option<i64>,
    pub previous_completed_at: Option<i64>,
    pub previous_series_id: Option<String>,
    pub generated_task_id: Option<String>,
    pub next_due_date: Option<String>,
    pub recurrence_ended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskToggleOutcome {
    pub data: AppData,
    pub task_id: String,
    pub task_title: String,
    pub completed: bool,
    pub completed_at: Option<i64>,
    pub previous_completed_at: Option<i64>,
    pub previous_series_id: Option<String>,
    pub generated_task_id: Option<String>,
    pub next_due_date: Option<String>,
    pub recurrence_ended: bool,
}

impl TaskToggleChange {
    fn with_data(self, data: AppData) -> TaskToggleOutcome {
        TaskToggleOutcome {
            data,
            task_id: self.task_id,
            task_title: self.task_title,
            completed: self.completed,
            completed_at: self.completed_at,
            previous_completed_at: self.previous_completed_at,
            previous_series_id: self.previous_series_id,
            generated_task_id: self.generated_task_id,
            next_due_date: self.next_due_date,
            recurrence_ended: self.recurrence_ended,
        }
    }
}

impl From<&TaskToggleOutcome> for TaskToggleChange {
    fn from(outcome: &TaskToggleOutcome) -> Self {
        Self {
            task_id: outcome.task_id.clone(),
            task_title: outcome.task_title.clone(),
            completed: outcome.completed,
            completed_at: outcome.completed_at,
            previous_completed_at: outcome.previous_completed_at,
            previous_series_id: outcome.previous_series_id.clone(),
            generated_task_id: outcome.generated_task_id.clone(),
            next_due_date: outcome.next_due_date.clone(),
            recurrence_ended: outcome.recurrence_ended,
        }
    }
}

pub fn toggle_task_in_place(
    data: &mut AppData,
    task_id: &str,
    now: i64,
) -> Option<TaskToggleChange> {
    let index = data.tasks.iter().position(|task| task.id == task_id)?;
    let target = &data.tasks[index];

    let next_done = !target.done;
    let previous_completed_at = target.completed_at;
    let previous_series_id = target.series_id.clone();
    let completed_at = next_done.then_some(now);
    let task_title = target.title.clone();

    let mut generated_task: Option<Task> = None;
    let mut next_due_date: Option<String> = None;
    let mut next_occurrence_index: Option<u32> = None;
    let mut recurrence_ended = false;
    let mut shared_series_id = previous_series_id.clone();

    if next_done
        && let Some(recurrence) = &target.recurrence
        && let Some(completed_at_value) = completed_at
        && completed_at_value != 0
    {
        let completed_on = to_date_key_local(completed_at_value);
        let base_due_date = target
            .due_date
            .clone()
            .unwrap_or_else(|| completed_on.clone());
        match get_next_occurrence(
            recurrence,
            &base_due_date,
            &completed_on,
            target.recurrence_index.unwrap_or(1),
        ) {
            Ok(Some(occurrence)) => {
                next_due_date = Some(occurrence.due_date);
                next_occurrence_index = Some(occurrence.occurrence_index);
            }
            Ok(None) => recurrence_ended = true,
            Err(_) => next_due_date = None,
        }

        if let (Some(due_date), Some(occurrence_index)) =
            (next_due_date.clone(), next_occurrence_index)
        {
            let series_id = previous_series_id
                .clone()
                .unwrap_or_else(|| new_id("series"));
            shared_series_id = Some(series_id.clone());
            let subtasks: Vec<Subtask> = target
                .subtasks
                .iter()
                .map(|subtask| Subtask {
                    id: new_id("sub"),
                    title: subtask.title.clone(),
                    done: false,
                })
                .collect();
            generated_task = Some(Task {
                id: new_id("task"),
                title: target.title.clone(),
                description: target.description.clone(),
                list_id: target.list_id.clone(),
                due_date: Some(due_date),
                due_time: target.due_time.clone(),
                reminder_lead_minutes: target.reminder_lead_minutes,
                reminder_fired_key: None,
                priority: target.priority,
                subtasks,
                recurrence: Some(recurrence.clone()),
                recurrence_index: Some(occurrence_index),
                series_id: Some(series_id),
                done: false,
                completed_at: None,
                created_at: completed_at_value,
            });
        }
    }

    let task = &mut data.tasks[index];
    task.done = next_done;
    task.completed_at = completed_at;
    if let Some(series_id) = &shared_series_id
        && task.series_id.as_deref() != Some(series_id.as_str())
    {
        task.series_id = Some(series_id.clone());
    }

    let generated_task_id = generated_task.as_ref().map(|task| task.id.clone());
    if let Some(generated) = generated_task {
        data.tasks.insert(0, generated);
    }

    Some(TaskToggleChange {
        task_id: task_id.to_string(),
        task_title,
        completed: next_done,
        completed_at,
        previous_completed_at,
        previous_series_id,
        generated_task_id,
        next_due_date,
        recurrence_ended,
    })
}

pub fn undo_task_toggle_in_place(data: &mut AppData, change: &TaskToggleChange, now: i64) {
    if let Some(generated_id) = &change.generated_task_id {
        data.tasks.retain(|task| task.id != *generated_id);
    }
    for task in data
        .tasks
        .iter_mut()
        .filter(|task| task.id == change.task_id)
    {
        if change.completed {
            if !task.done || task.completed_at != change.completed_at {
                continue;
            }
            task.done = false;
            task.completed_at = None;
            task.series_id = change.previous_series_id.clone();
        } else if !task.done {
            task.done = true;
            task.completed_at = Some(change.previous_completed_at.unwrap_or(now));
        }
    }
}

pub fn toggle_task_in_data(data: &AppData, task_id: &str, now: i64) -> Option<TaskToggleOutcome> {
    let mut next = data.clone();
    let change = toggle_task_in_place(&mut next, task_id, now)?;
    Some(change.with_data(next))
}

pub fn undo_task_toggle(data: &AppData, outcome: &TaskToggleOutcome, now: i64) -> AppData {
    let mut next = data.clone();
    undo_task_toggle_in_place(&mut next, &TaskToggleChange::from(outcome), now);
    next
}
