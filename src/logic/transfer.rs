//! Pure merge logic for importing a Relay JSON backup.

use chrono::{Local, TimeZone};

use crate::logic::workspace_data::AppData;

/// Default file name offered by the export dialog for the given local time.
pub fn export_file_name(now_ms: i64) -> String {
    let datetime = Local
        .timestamp_millis_opt(now_ms)
        .single()
        .unwrap_or_else(|| Local.timestamp_millis_opt(0).single().expect("epoch"));
    format!("relay-export-{}.json", datetime.format("%Y%m%d-%H%M%S"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MergeSummary {
    pub lists_added: usize,
    pub tasks_added: usize,
}

/// Adds lists and tasks from `incoming` whose ids are not already present.
/// Existing current data is kept untouched; imported tasks pointing at a list
/// that does not exist fall back to the first current list.
pub fn merge_imported_data(current: &mut AppData, incoming: &AppData) -> MergeSummary {
    let mut summary = MergeSummary::default();
    for list in &incoming.lists {
        if list.id.trim().is_empty() || current.lists.iter().any(|item| item.id == list.id) {
            continue;
        }
        current.lists.push(list.clone());
        summary.lists_added += 1;
    }
    let fallback_list = current.lists.first().map(|list| list.id.clone());
    for task in &incoming.tasks {
        if task.id.trim().is_empty() || current.tasks.iter().any(|item| item.id == task.id) {
            continue;
        }
        let mut task = task.clone();
        if !current.lists.iter().any(|list| list.id == task.list_id)
            && let Some(fallback) = fallback_list.as_ref()
        {
            task.list_id = fallback.clone();
        }
        current.tasks.push(task);
        summary.tasks_added += 1;
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::workspace_data::{ListIconKey, ListMeta, Task, TaskPriority};

    fn list(id: &str, name: &str) -> ListMeta {
        ListMeta {
            id: id.to_owned(),
            name: name.to_owned(),
            icon: ListIconKey::Folder,
        }
    }

    fn task(id: &str, list_id: &str) -> Task {
        Task {
            id: id.to_owned(),
            title: id.to_owned(),
            description: String::new(),
            list_id: list_id.to_owned(),
            due_date: None,
            due_time: None,
            reminder_lead_minutes: None,
            reminder_fired_key: None,
            priority: TaskPriority::P4,
            subtasks: Vec::new(),
            recurrence: None,
            recurrence_index: None,
            series_id: None,
            done: false,
            completed_at: None,
            created_at: 0,
        }
    }

    #[test]
    fn merge_adds_missing_lists_and_tasks_and_skips_duplicates() {
        let mut current = AppData {
            lists: vec![list("work", "Work")],
            tasks: vec![task("t1", "work")],
        };
        let incoming = AppData {
            lists: vec![list("work", "Work"), list("home", "Home")],
            tasks: vec![task("t1", "work"), task("t2", "home")],
        };
        let summary = merge_imported_data(&mut current, &incoming);
        assert_eq!(
            summary,
            MergeSummary {
                lists_added: 1,
                tasks_added: 1
            }
        );
        assert_eq!(current.lists.len(), 2);
        assert_eq!(current.tasks.len(), 2);
        assert!(current.tasks.iter().any(|item| item.id == "t2"));
    }

    #[test]
    fn merge_remaps_orphan_tasks_to_first_current_list() {
        let mut current = AppData {
            lists: vec![list("work", "Work")],
            tasks: Vec::new(),
        };
        let incoming = AppData {
            lists: Vec::new(),
            tasks: vec![task("t9", "deleted-list")],
        };
        let summary = merge_imported_data(&mut current, &incoming);
        assert_eq!(summary.tasks_added, 1);
        assert_eq!(current.tasks[0].list_id, "work");
    }

    #[test]
    fn export_file_name_uses_local_timestamp_format() {
        let name = export_file_name(1_767_225_600_000);
        assert!(name.starts_with("relay-export-"));
        assert!(name.ends_with(".json"));
        assert_eq!(name.len(), "relay-export-".len() + 15 + ".json".len());
    }
}
