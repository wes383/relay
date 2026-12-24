//! Completion toggling and undo for regular and recurring tasks.

use super::with_tasks;
use crate::logic::date_key::to_date_key_local;
use crate::logic::recurrence::get_next_occurrence;
use crate::logic::workspace_data::{AppData, Subtask, Task, new_id};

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

pub fn toggle_task_in_data(data: &AppData, task_id: &str, now: i64) -> Option<TaskToggleOutcome> {
    let target = data.tasks.iter().find(|task| task.id == task_id)?;

    let next_done = !target.done;
    let previous_completed_at = target.completed_at;
    let previous_series_id = target.series_id.clone();
    let completed_at = next_done.then_some(now);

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
            let mut next_recurrence = recurrence.clone();
            if let Some(weekdays) = &recurrence.weekdays {
                next_recurrence.weekdays = Some(weekdays.clone());
            }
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
                priority: target.priority,
                subtasks,
                recurrence: Some(next_recurrence),
                recurrence_index: Some(occurrence_index),
                series_id: Some(series_id),
                done: false,
                completed_at: None,
                created_at: completed_at_value,
            });
        }
    }

    let tasks: Vec<Task> = data
        .tasks
        .iter()
        .map(|task| {
            if task.id != task_id {
                return task.clone();
            }
            let mut next_task = task.clone();
            next_task.done = next_done;
            next_task.completed_at = completed_at;
            if let Some(series_id) = &shared_series_id
                && task.series_id.as_deref() != Some(series_id.as_str())
            {
                next_task.series_id = Some(series_id.clone());
            }
            next_task
        })
        .collect();

    let generated_task_id = generated_task.as_ref().map(|task| task.id.clone());
    let tasks = if let Some(generated) = generated_task {
        let mut next = Vec::with_capacity(tasks.len() + 1);
        next.push(generated);
        next.extend(tasks);
        next
    } else {
        tasks
    };

    Some(TaskToggleOutcome {
        data: with_tasks(data, tasks),
        task_id: task_id.to_string(),
        task_title: target.title.clone(),
        completed: next_done,
        completed_at,
        previous_completed_at,
        previous_series_id,
        generated_task_id,
        next_due_date,
        recurrence_ended,
    })
}

pub fn undo_task_toggle(data: &AppData, outcome: &TaskToggleOutcome, now: i64) -> AppData {
    let remaining: Vec<Task> = match &outcome.generated_task_id {
        Some(generated_id) => data
            .tasks
            .iter()
            .filter(|task| task.id != *generated_id)
            .cloned()
            .collect(),
        None => data.tasks.clone(),
    };

    let tasks = remaining
        .into_iter()
        .map(|task| {
            if task.id != outcome.task_id {
                return task;
            }
            if outcome.completed {
                if !task.done || task.completed_at != outcome.completed_at {
                    return task;
                }
                let mut restored = task;
                restored.done = false;
                restored.completed_at = None;
                restored.series_id = outcome.previous_series_id.clone();
                return restored;
            }
            if !task.done {
                let mut restored = task;
                restored.done = true;
                restored.completed_at = Some(outcome.previous_completed_at.unwrap_or(now));
                restored
            } else {
                task
            }
        })
        .collect();
    with_tasks(data, tasks)
}
