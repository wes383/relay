use crate::logic::sidebar::{
    LIST_ICON_OPTIONS, ListRowAffordances, list_row_affordances, list_task_count, list_task_counts,
    nav_counts,
};
use crate::logic::task_mutations::{add_list, edit_list, remove_list};
use crate::logic::workspace_data::{AppData, ListIconKey, ListMeta, Task, TaskPriority};

fn list(id: &str, name: &str, icon: ListIconKey) -> ListMeta {
    ListMeta {
        id: id.to_string(),
        name: name.to_string(),
        icon,
    }
}

fn task(id: &str, list_id: &str, done: bool, due_date: Option<&str>) -> Task {
    Task {
        id: id.to_string(),
        title: id.to_string(),
        description: String::new(),
        list_id: list_id.to_string(),
        due_date: due_date.map(str::to_string),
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

fn sample_data() -> AppData {
    AppData {
        lists: vec![
            list("a", "工作", ListIconKey::Briefcase),
            list("b", "生活", ListIconKey::Home),
        ],
        tasks: vec![
            task("t1", "a", false, Some("2026-12-20")),
            task("t2", "a", false, Some("2026-12-23")),
            task("t3", "b", false, Some("2026-12-24")),
            task("t4", "b", false, None),
            task("t5", "a", true, Some("2026-12-22")),
        ],
    }
}

#[test]
fn nav_counts_match_web_sidebar_definitions() {
    let counts = nav_counts(&sample_data(), "2026-12-23");
    assert_eq!(counts.my_tasks, 4);
    assert_eq!(counts.today, 2);
    assert_eq!(counts.completed, 1);
}

#[test]
fn nav_counts_ignore_empty_due_dates() {
    let data = AppData {
        lists: vec![list("a", "工作", ListIconKey::Briefcase)],
        tasks: vec![task("t1", "a", false, Some(""))],
    };
    let counts = nav_counts(&data, "2026-12-23");
    assert_eq!(counts.my_tasks, 1);
    assert_eq!(counts.today, 0);
}

#[test]
fn list_task_count_counts_only_open_tasks_in_list() {
    let data = sample_data();
    assert_eq!(list_task_count(&data, "a"), 2);
    assert_eq!(list_task_count(&data, "b"), 2);
    assert_eq!(list_task_count(&data, "missing"), 0);
}

#[test]
fn list_task_counts_matches_per_list_counts_for_all_lists() {
    let data = sample_data();
    let counts = list_task_counts(&data);
    assert_eq!(counts.get("a"), Some(&2));
    assert_eq!(counts.get("b"), Some(&2));
    assert_eq!(counts.len(), data.lists.len());
    for list in &data.lists {
        assert_eq!(counts[&list.id], list_task_count(&data, &list.id));
    }
}

#[test]
fn list_icon_options_cover_all_thirty_icons_in_stable_order() {
    assert_eq!(LIST_ICON_OPTIONS.len(), 30);
    assert_eq!(LIST_ICON_OPTIONS[0], ListIconKey::Book);
    assert_eq!(LIST_ICON_OPTIONS[5], ListIconKey::Folder);
    assert_eq!(LIST_ICON_OPTIONS[29], ListIconKey::Car);
    for (index, key) in LIST_ICON_OPTIONS.iter().enumerate() {
        assert!(!LIST_ICON_OPTIONS[..index].contains(key));
    }
}

#[test]
fn list_row_resting_hover_menu_and_focus_swap_count_for_trigger() {
    assert_eq!(
        list_row_affordances(false, false, false, false, false),
        ListRowAffordances {
            count: true,
            menu_trigger: false
        }
    );
    for (menu_open, focus_visible, row_hovered) in [
        (false, false, true),
        (true, false, false),
        (false, true, false),
    ] {
        assert_eq!(
            list_row_affordances(false, menu_open, focus_visible, false, row_hovered),
            ListRowAffordances {
                count: false,
                menu_trigger: true
            }
        );
    }
}

#[test]
fn list_row_sheet_shows_count_and_trigger_side_by_side() {
    assert_eq!(
        list_row_affordances(false, false, false, true, false),
        ListRowAffordances {
            count: true,
            menu_trigger: true
        }
    );
    assert_eq!(
        list_row_affordances(false, true, false, true, false),
        ListRowAffordances {
            count: false,
            menu_trigger: true
        }
    );
}

#[test]
fn list_row_drag_shows_only_count_never_the_menu_trigger() {
    for (menu_open, focus_visible, sheet, row_hovered) in [
        (false, false, false, false),
        (false, false, false, true),
        (false, false, true, false),
        (true, true, true, true),
    ] {
        assert_eq!(
            list_row_affordances(true, menu_open, focus_visible, sheet, row_hovered),
            ListRowAffordances {
                count: true,
                menu_trigger: false
            }
        );
    }
}

#[test]
fn add_list_appends_without_mutating_input() {
    let data = sample_data();
    let next = add_list(&data, list("c", "学习", ListIconKey::Book));
    assert_eq!(data.lists.len(), 2);
    assert_eq!(next.lists.len(), 3);
    assert_eq!(next.lists[2].id, "c");
    assert_eq!(next.lists[2].name, "学习");
    assert_eq!(next.lists[2].icon, ListIconKey::Book);
}

#[test]
fn edit_list_updates_name_and_icon() {
    let data = sample_data();
    let next = edit_list(&data, "b", "个人", ListIconKey::Star).expect("updated");
    assert_eq!(next.lists[1].name, "个人");
    assert_eq!(next.lists[1].icon, ListIconKey::Star);
    assert_eq!(data.lists[1].name, "生活");
    assert!(edit_list(&data, "missing", "x", ListIconKey::Book).is_none());
}

#[test]
fn remove_list_deletes_its_tasks_and_refuses_last_list() {
    let data = sample_data();
    let next = remove_list(&data, "a").expect("removed");
    assert_eq!(next.lists.len(), 1);
    assert_eq!(next.lists[0].id, "b");
    assert!(next.tasks.iter().all(|task| task.list_id == "b"));
    assert_eq!(next.tasks.len(), 2);
    assert!(remove_list(&next, "b").is_none());
    assert!(remove_list(&data, "missing").is_none());
}
