//! Pure batch selection and bulk task mutations for the list view.

use std::collections::{BTreeSet, HashSet};

use crate::logic::task_mutations::{set_task_reminder_in_place, toggle_task_in_place};
use crate::logic::workspace_data::{AppData, TaskPriority};
use crate::logic::workspace_view::WorkspaceView;

/// Task ids in the exact visible order of the list view (flat or grouped).
pub fn visible_task_ids(view: &WorkspaceView<'_>) -> Vec<String> {
    if view.flat_mode {
        view.flat_tasks.iter().map(|task| task.id.clone()).collect()
    } else {
        view.groups
            .iter()
            .flat_map(|group| group.tasks.iter().map(|task| task.id.clone()))
            .collect()
    }
}

/// Adds or removes `task_id` from the selection; returns whether it is selected.
pub fn toggle_selected(selected: &mut BTreeSet<String>, task_id: &str) -> bool {
    if selected.remove(task_id) {
        false
    } else {
        selected.insert(task_id.to_owned());
        true
    }
}

/// Inclusive range of visible ids between `anchor` and `target` (either order).
pub fn range_selected(visible: &[String], anchor: &str, target: &str) -> Option<Vec<String>> {
    let start = visible.iter().position(|id| id == anchor)?;
    let end = visible.iter().position(|id| id == target)?;
    let (low, high) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    Some(visible[low..=high].to_vec())
}

/// Marks every selected task complete/incomplete through the canonical toggle
/// path so recurring tasks still advance to their next occurrence.
pub fn batch_set_done(data: &mut AppData, ids: &[String], done: bool, now_ms: i64) -> usize {
    let targets: Vec<String> = data
        .tasks
        .iter()
        .filter(|task| task.done != done && ids.iter().any(|id| id == &task.id))
        .map(|task| task.id.clone())
        .collect();
    let mut changed = 0;
    for id in targets {
        if toggle_task_in_place(data, &id, now_ms).is_some() {
            changed += 1;
        }
    }
    changed
}

pub fn batch_set_priority(data: &mut AppData, ids: &[String], priority: TaskPriority) -> usize {
    let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let mut changed = 0;
    for task in &mut data.tasks {
        if ids.contains(task.id.as_str()) && task.priority != priority {
            task.priority = priority;
            changed += 1;
        }
    }
    changed
}

pub fn batch_move_to_list(data: &mut AppData, ids: &[String], list_id: &str) -> usize {
    if !data.lists.iter().any(|list| list.id == list_id) {
        return 0;
    }
    let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let mut changed = 0;
    for task in &mut data.tasks {
        if ids.contains(task.id.as_str()) && task.list_id != list_id {
            task.list_id = list_id.to_owned();
            changed += 1;
        }
    }
    changed
}

/// Applies a reminder lead (`None` = clear) to selected tasks that have both a
/// due date and a due time; tasks without a due time keep no reminder.
pub fn batch_set_reminder(data: &mut AppData, ids: &[String], lead_minutes: Option<u32>) -> usize {
    let targets: Vec<String> = data
        .tasks
        .iter()
        .filter(|task| ids.iter().any(|id| id == &task.id))
        .map(|task| task.id.clone())
        .collect();
    let mut changed = 0;
    for id in targets {
        if set_task_reminder_in_place(data, &id, lead_minutes) {
            changed += 1;
        }
    }
    changed
}

pub fn batch_delete(data: &mut AppData, ids: &[String]) -> usize {
    let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let before = data.tasks.len();
    data.tasks.retain(|task| !ids.contains(task.id.as_str()));
    before - data.tasks.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::i18n::Locale;
    use crate::logic::workspace_data::{GroupBy, NavId, SortKey, TabId, ViewMode};
    use crate::logic::workspace_data::{ListIconKey, ListMeta, Task, TaskPriority};
    use crate::logic::workspace_view::{WorkspaceViewInput, derive_workspace_view};

    fn task(id: &str, list: &str, done: bool) -> Task {
        Task {
            id: id.to_owned(),
            title: id.to_owned(),
            description: String::new(),
            list_id: list.to_owned(),
            due_date: None,
            due_time: None,
            reminder_lead_minutes: None,
            reminder_fired_key: None,
            priority: TaskPriority::P4,
            subtasks: Vec::new(),
            recurrence: None,
            recurrence_index: None,
            series_id: None,
            done,
            completed_at: None,
            created_at: 0,
        }
    }

    fn data() -> AppData {
        AppData {
            lists: vec![
                ListMeta {
                    id: "work".to_owned(),
                    name: "Work".to_owned(),
                    icon: ListIconKey::Briefcase,
                },
                ListMeta {
                    id: "home".to_owned(),
                    name: "Home".to_owned(),
                    icon: ListIconKey::Home,
                },
            ],
            tasks: vec![
                task("a", "work", false),
                task("b", "work", false),
                task("c", "work", true),
            ],
        }
    }

    #[test]
    fn toggle_and_range_follow_visible_order() {
        let mut selected = BTreeSet::new();
        assert!(toggle_selected(&mut selected, "b"));
        assert!(selected.contains("b"));
        assert!(!toggle_selected(&mut selected, "b"));
        assert!(selected.is_empty());

        let visible: Vec<String> = ["a", "b", "c", "d"].map(str::to_owned).into();
        assert_eq!(
            range_selected(&visible, "b", "d"),
            Some(vec!["b".to_owned(), "c".to_owned(), "d".to_owned()])
        );
        assert_eq!(
            range_selected(&visible, "d", "b"),
            Some(vec!["b".to_owned(), "c".to_owned(), "d".to_owned()])
        );
        assert_eq!(range_selected(&visible, "missing", "b"), None);
    }

    #[test]
    fn visible_task_ids_flatten_grouped_and_flat_views() {
        let data = data();
        let view = derive_workspace_view(&WorkspaceViewInput {
            data: &data,
            active_nav: NavId::MyTasks,
            active_list_id: None,
            active_tab: TabId::All,
            sort_by: SortKey::Due,
            group_by: GroupBy::None,
            completed_sort_by: SortKey::Completed,
            view_mode: ViewMode::List,
            today: "2026-12-26",
            locale: Locale::En,
            date_order: None,
        });
        let ids = visible_task_ids(&view);
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&"a".to_owned()) && ids.contains(&"b".to_owned()));
    }

    #[test]
    fn batch_mutations_update_only_selected_tasks() {
        let mut data = data();
        let ids = vec!["a".to_owned(), "c".to_owned()];
        assert_eq!(batch_set_done(&mut data, &ids, true, 100), 1);
        assert!(data.tasks.iter().find(|t| t.id == "a").unwrap().done);
        assert!(!data.tasks.iter().find(|t| t.id == "b").unwrap().done);

        assert_eq!(batch_set_priority(&mut data, &ids, TaskPriority::P1), 2);
        assert_eq!(
            data.tasks.iter().find(|t| t.id == "b").unwrap().priority,
            TaskPriority::P4
        );

        assert_eq!(batch_move_to_list(&mut data, &ids, "home"), 2);
        assert_eq!(batch_move_to_list(&mut data, &ids, "missing"), 0);
        assert!(
            data.tasks
                .iter()
                .filter(|t| ids.contains(&t.id))
                .all(|t| t.list_id == "home")
        );

        assert_eq!(batch_delete(&mut data, &["a".to_owned()]), 1);
        assert_eq!(data.tasks.len(), 2);
        assert!(!data.tasks.iter().any(|t| t.id == "a"));
    }

    #[test]
    fn batch_set_reminder_updates_due_tasks_and_skips_undated_tasks() {
        let mut data = data();
        data.tasks[0].due_date = Some("2026-12-26".to_owned());
        data.tasks[0].due_time = Some("09:30".to_owned());
        data.tasks[1].due_date = Some("2026-12-26".to_owned());
        data.tasks[1].due_time = Some("10:00".to_owned());
        data.tasks[1].reminder_fired_key = Some("old".to_owned());
        let ids = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];

        assert_eq!(batch_set_reminder(&mut data, &ids, Some(15)), 2);
        assert_eq!(data.tasks[0].reminder_lead_minutes, Some(15));
        assert_eq!(data.tasks[1].reminder_lead_minutes, Some(15));
        assert_eq!(data.tasks[1].reminder_fired_key, None);
        assert_eq!(data.tasks[2].reminder_lead_minutes, None);
        assert_eq!(batch_set_reminder(&mut data, &ids, Some(15)), 0);
        assert_eq!(batch_set_reminder(&mut data, &ids, None), 2);
    }
}
