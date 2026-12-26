//! In-place task edits that leave non-target tasks untouched (no full-list clone).

use crate::logic::limits::{MAX_TASK_DESCRIPTION_CHARS, MAX_TASK_TITLE_CHARS, clamp_chars};
use crate::logic::recurrence::{RecurrenceRule, with_recurrence_anchor};
use crate::logic::reminder::clamp_reminder_lead_minutes;
use crate::logic::workspace_data::{AppData, Subtask, Task, TaskDraft, TaskPriority};

fn with_task_mut(data: &mut AppData, task_id: &str, apply: impl FnOnce(&mut Task)) -> bool {
    let Some(index) = data.tasks.iter().position(|task| task.id == task_id) else {
        return false;
    };
    apply(&mut data.tasks[index]);
    true
}

pub fn edit_task_in_place(data: &mut AppData, task_id: &str, draft: TaskDraft) -> bool {
    let due_date = draft.due_date.filter(|value| !value.is_empty());
    let due_time = due_date
        .as_ref()
        .and_then(|_| draft.due_time.filter(|value| !value.is_empty()));
    let reminder_lead_minutes = due_time
        .as_ref()
        .and(draft.reminder_lead_minutes)
        .map(clamp_reminder_lead_minutes);
    let title = clamp_chars(&draft.title, MAX_TASK_TITLE_CHARS);
    let description = clamp_chars(&draft.description, MAX_TASK_DESCRIPTION_CHARS);
    with_task_mut(data, task_id, move |task| {
        let due_changed = task.due_date != due_date || task.due_time != due_time;
        let reminder_changed = task.reminder_lead_minutes != reminder_lead_minutes;
        task.title = title;
        task.description = description;
        task.list_id = draft.list_id;
        task.due_date = due_date;
        task.due_time = due_time;
        task.reminder_lead_minutes = reminder_lead_minutes;
        if due_changed || reminder_changed {
            task.reminder_fired_key = None;
        }
        task.priority = draft.priority;
        task.recurrence = draft.recurrence;
    })
}

pub fn delete_task_in_place(data: &mut AppData, task_id: &str) -> bool {
    let Some(index) = data.tasks.iter().position(|task| task.id == task_id) else {
        return false;
    };
    data.tasks.remove(index);
    true
}

pub fn set_task_title_in_place(data: &mut AppData, task_id: &str, title: &str) -> bool {
    let title = clamp_chars(title, MAX_TASK_TITLE_CHARS);
    with_task_mut(data, task_id, move |task| task.title = title)
}

pub fn set_task_description_in_place(data: &mut AppData, task_id: &str, description: &str) -> bool {
    let description = clamp_chars(description, MAX_TASK_DESCRIPTION_CHARS);
    with_task_mut(data, task_id, move |task| task.description = description)
}

pub fn set_task_list_in_place(data: &mut AppData, task_id: &str, list_id: &str) -> bool {
    with_task_mut(data, task_id, |task| task.list_id = list_id.to_string())
}

pub fn set_task_priority_in_place(
    data: &mut AppData,
    task_id: &str,
    priority: TaskPriority,
) -> bool {
    with_task_mut(data, task_id, |task| task.priority = priority)
}

pub fn set_task_due_in_place(
    data: &mut AppData,
    task_id: &str,
    due_date: Option<&str>,
    due_time: Option<&str>,
) -> bool {
    let due_date = due_date
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let due_time = due_date
        .as_ref()
        .and_then(|_| due_time.filter(|value| !value.is_empty()))
        .map(str::to_owned);
    with_task_mut(data, task_id, |task| {
        let next_recurrence = match task.recurrence.as_ref() {
            None => None,
            Some(_) if due_date.is_none() => None,
            Some(_) if due_date == task.due_date => task.recurrence.clone(),
            Some(rule) => {
                let next_date = due_date.as_deref().unwrap_or_default();
                with_recurrence_anchor(Some(rule), next_date, None)
                    .ok()
                    .flatten()
                    .or_else(|| task.recurrence.clone())
            }
        };
        let due_changed = task.due_date != due_date || task.due_time != due_time;
        task.due_date = due_date;
        task.due_time = due_time;
        task.recurrence = next_recurrence;
        if task.due_date.is_none() || task.due_time.is_none() {
            task.reminder_lead_minutes = None;
        }
        if due_changed || task.reminder_lead_minutes.is_none() {
            task.reminder_fired_key = None;
        }
    })
}

/// Sets a task's reminder lead time (`Some(0)` = at the due time). Reminders
/// require both a due date and a due time; without them the reminder clears.
/// Returns `false` when the task is missing or the stored value is unchanged.
pub fn set_task_reminder_in_place(
    data: &mut AppData,
    task_id: &str,
    lead_minutes: Option<u32>,
) -> bool {
    let Some(index) = data.tasks.iter().position(|task| task.id == task_id) else {
        return false;
    };
    let task = &mut data.tasks[index];
    let can_remind = task
        .due_date
        .as_deref()
        .is_some_and(|value| !value.is_empty())
        && task
            .due_time
            .as_deref()
            .is_some_and(|value| !value.is_empty());
    let next = lead_minutes
        .filter(|_| can_remind)
        .map(clamp_reminder_lead_minutes);
    if task.reminder_lead_minutes == next {
        return false;
    }
    task.reminder_lead_minutes = next;
    task.reminder_fired_key = None;
    true
}

pub fn set_task_recurrence_in_place(
    data: &mut AppData,
    task_id: &str,
    rule: Option<RecurrenceRule>,
    today: &str,
) -> bool {
    let Some(rule) = rule else {
        return with_task_mut(data, task_id, |task| task.recurrence = None);
    };
    let Some(task) = data.tasks.iter_mut().find(|task| task.id == task_id) else {
        return false;
    };
    let had_due_date = task
        .due_date
        .as_deref()
        .is_some_and(|value| !value.is_empty());
    let due_date = if had_due_date {
        task.due_date.clone().unwrap_or_else(|| today.to_string())
    } else {
        today.to_string()
    };
    let Ok(Some(anchored)) =
        with_recurrence_anchor(Some(&rule), &due_date, task.recurrence.as_ref())
    else {
        return false;
    };
    task.due_date = Some(due_date);
    if !had_due_date {
        task.due_time = None;
    }
    task.recurrence = Some(anchored);
    true
}

pub fn set_task_completed_at_in_place(
    data: &mut AppData,
    task_id: &str,
    completed_at: i64,
) -> bool {
    with_task_mut(data, task_id, |task| {
        task.completed_at = Some(completed_at);
    })
}

pub fn add_subtask_in_place(data: &mut AppData, task_id: &str, subtask: Subtask) -> bool {
    with_task_mut(data, task_id, move |task| task.subtasks.push(subtask))
}

pub fn toggle_subtask_in_place(data: &mut AppData, task_id: &str, subtask_id: &str) -> bool {
    with_task_mut(data, task_id, |task| {
        if let Some(subtask) = task.subtasks.iter_mut().find(|item| item.id == subtask_id) {
            subtask.done = !subtask.done;
        }
    })
}

pub fn delete_subtask_in_place(data: &mut AppData, task_id: &str, subtask_id: &str) -> bool {
    with_task_mut(data, task_id, |task| {
        task.subtasks.retain(|item| item.id != subtask_id);
    })
}
