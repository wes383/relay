//! Deterministic repair of valid JSON payloads with broken relational invariants.

use std::collections::HashSet;

use crate::logic::workspace_data::{ListMeta, create_initial_data, new_id};

use super::types::{STORAGE_VERSION, StoredState};

pub fn sanitize_loaded_state(state: &mut StoredState, today: &str, now_ms: i64) -> bool {
    let mut changed = false;
    if state.version != STORAGE_VERSION {
        state.version = STORAGE_VERSION;
        changed = true;
    }
    let normalized_layout = state.layout.normalized();
    if normalized_layout != state.layout {
        state.layout = normalized_layout;
        changed = true;
    }

    if state.data.lists.is_empty() {
        state
            .data
            .lists
            .push(default_list_meta(today, state.settings.locale));
        changed = true;
    }

    let mut list_ids: HashSet<String> = HashSet::new();
    for list in &mut state.data.lists {
        if list.id.trim().is_empty() || list_ids.contains(&list.id) {
            list.id = unique_id("list", &list_ids);
            changed = true;
        }
        list_ids.insert(list.id.clone());
        if list.name.trim().is_empty() {
            list.name = crate::strings::messages(state.settings.locale)
                .common
                .uncategorized
                .to_string();
            changed = true;
        }
    }

    if state
        .settings
        .startup_list_id
        .as_ref()
        .is_some_and(|id| !list_ids.contains(id))
    {
        state.settings.startup_list_id = None;
        if state.settings.startup_view == crate::logic::startup::StartupView::List {
            state.settings.startup_view = crate::logic::startup::StartupView::All;
        }
        changed = true;
    }
    if state
        .last_visited
        .list_id
        .as_ref()
        .is_some_and(|id| !list_ids.contains(id))
    {
        state.last_visited.list_id = None;
        changed = true;
    }

    let fallback_list_id = state.data.lists[0].id.clone();
    let mut task_ids: HashSet<String> = HashSet::new();
    let mut subtask_ids: HashSet<String> = HashSet::new();
    for task in &mut state.data.tasks {
        if task.id.trim().is_empty() || task_ids.contains(&task.id) {
            task.id = unique_id("task", &task_ids);
            changed = true;
        }
        task_ids.insert(task.id.clone());
        if !list_ids.contains(&task.list_id) {
            task.list_id = fallback_list_id.clone();
            changed = true;
        }
        if task.created_at <= 0 {
            task.created_at = now_ms;
            changed = true;
        }
        if crate::logic::reminder::sanitize_task_reminder(task) {
            changed = true;
        }
        subtask_ids.clear();
        for subtask in &mut task.subtasks {
            if subtask.id.trim().is_empty() || subtask_ids.contains(&subtask.id) {
                subtask.id = unique_id("subtask", &subtask_ids);
                changed = true;
            }
            subtask_ids.insert(subtask.id.clone());
        }
    }

    changed
}

fn default_list_meta(today: &str, locale: crate::logic::i18n::Locale) -> ListMeta {
    create_initial_data(today, locale)
        .lists
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn unique_id(prefix: &str, taken: &HashSet<String>) -> String {
    loop {
        let candidate = new_id(prefix);
        if !taken.contains(&candidate) {
            return candidate;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::startup::{LastVisitedView, StartupView};
    use crate::logic::workspace_data::NavId;

    #[test]
    fn missing_startup_list_falls_back_to_all() {
        let mut state = StoredState::default();
        state.settings.startup_view = StartupView::List;
        state.settings.startup_list_id = Some("deleted".to_owned());
        state.last_visited = LastVisitedView {
            nav: NavId::MyTasks,
            list_id: Some("deleted".to_owned()),
        };
        assert!(sanitize_loaded_state(&mut state, "2026-12-25", 42));
        assert_eq!(state.settings.startup_view, StartupView::All);
        assert_eq!(state.settings.startup_list_id, None);
        assert_eq!(state.last_visited.list_id, None);
    }

    #[test]
    fn reminder_fields_are_sanitized_for_loaded_tasks() {
        let mut state = StoredState::default();
        let mut task = create_initial_data("2026-12-25", crate::logic::i18n::Locale::Zh)
            .tasks
            .into_iter()
            .next()
            .expect("seed task");
        task.id = "task-reminder".to_string();
        task.due_date = Some("2026-12-26".to_string());
        task.due_time = None;
        task.reminder_lead_minutes = Some(15);
        task.reminder_fired_key = Some("stale".to_string());
        state.data.tasks.push(task);

        assert!(sanitize_loaded_state(&mut state, "2026-12-25", 42));
        let stored = state
            .data
            .tasks
            .iter()
            .find(|task| task.id == "task-reminder")
            .expect("task kept");
        assert_eq!(stored.reminder_lead_minutes, None);
        assert_eq!(stored.reminder_fired_key, None);
    }
}
