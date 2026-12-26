//! Seed workspace data and locale switching for untouched seed content.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::logic::date_key::{add_days, local_timestamp_for_date_key};
use crate::logic::i18n::Locale;

use super::seed_defs::{SEED_LIST_DEFS, SEED_TASK_DEFS};
use super::types::{AppData, ListMeta, Subtask, Task, TaskPriority};

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

pub fn create_initial_data(today: &str, locale: Locale) -> AppData {
    create_initial_data_with_clock(today, locale, now_millis())
}

pub fn create_initial_data_with_clock(today: &str, locale: Locale, now: i64) -> AppData {
    let lists = SEED_LIST_DEFS
        .iter()
        .map(|def| ListMeta {
            id: def.id.to_string(),
            name: def.name.get(locale).to_string(),
            icon: def.icon,
        })
        .collect();

    let tasks = SEED_TASK_DEFS
        .iter()
        .enumerate()
        .map(|(index, def)| Task {
            id: def.id.to_string(),
            title: def.title.get(locale).to_string(),
            description: def.description.get(locale).to_string(),
            list_id: def.list_id.to_string(),
            due_date: Some(add_days(today, def.due_offset)),
            due_time: def.due_time.map(str::to_string),
            reminder_lead_minutes: None,
            reminder_fired_key: None,
            priority: def.priority.unwrap_or(TaskPriority::P4),
            subtasks: def
                .subtasks
                .map(|subtasks| {
                    subtasks
                        .iter()
                        .map(|subtask| Subtask {
                            id: subtask.id.to_string(),
                            title: subtask.title.get(locale).to_string(),
                            done: subtask.done,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            recurrence: None,
            recurrence_index: None,
            series_id: None,
            done: def.done.unwrap_or(false),
            completed_at: def.completed_at_offset.map(|(offset_days, hour, minute)| {
                let date_key = add_days(today, offset_days);
                local_timestamp_for_date_key(&date_key, hour, minute)
            }),
            created_at: now - (60 - (index + 1) as i64) * 60_000,
        })
        .collect();

    AppData { lists, tasks }
}

/// Translate untouched seed content when switching the interface language.
pub fn localize_seed_data(data: &AppData, from: Locale, to: Locale) -> AppData {
    if from == to {
        return data.clone();
    }

    let mut changed = false;
    let mut lists = data.lists.clone();
    for list in &mut lists {
        let Some(def) = SEED_LIST_DEFS.iter().find(|def| def.id == list.id) else {
            continue;
        };
        if list.name == def.name.get(from) {
            list.name = def.name.get(to).to_string();
            changed = true;
        }
    }

    let mut tasks = data.tasks.clone();
    for task in &mut tasks {
        let Some(def) = SEED_TASK_DEFS.iter().find(|def| def.id == task.id) else {
            continue;
        };
        if task.title == def.title.get(from) {
            task.title = def.title.get(to).to_string();
            changed = true;
        }
        if task.description == def.description.get(from) {
            task.description = def.description.get(to).to_string();
            changed = true;
        }
        if let Some(subtask_defs) = def.subtasks
            && !task.subtasks.is_empty()
        {
            let mut subtasks_changed = false;
            for subtask in &mut task.subtasks {
                let Some(subtask_def) = subtask_defs.iter().find(|def| def.id == subtask.id) else {
                    continue;
                };
                if subtask.title == subtask_def.title.get(from) {
                    subtask.title = subtask_def.title.get(to).to_string();
                    subtasks_changed = true;
                }
            }
            if subtasks_changed {
                changed = true;
            }
        }
    }

    if changed {
        AppData { lists, tasks }
    } else {
        data.clone()
    }
}
