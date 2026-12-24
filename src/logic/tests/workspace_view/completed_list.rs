use super::helpers::{TODAY, full_data, ids, view_with};
use crate::logic::workspace_data::{GroupBy, NavId, SortKey, TabId, ViewMode, sort_done_tasks};
use crate::logic::workspace_view::{TaskGroupAddDefaults, TaskGroupDropUpdate};

// describe("已完成视图")
// web test: "只包含已完成待办，强制列表平铺并按完成时间排序"
#[test]
fn completed_view_forces_flat_list_sorted_by_completion() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Completed;
        input.view_mode = ViewMode::Board;
    });

    assert_eq!(view.view_label, "已完成");
    assert!(view.is_completed_view);
    assert!(!view.is_today_view);
    assert!(!view.show_overdue_date);
    assert!(view.list_only);
    assert_eq!(view.effective_view_mode, ViewMode::List);
    assert!(!view.tabs_enabled);
    assert_eq!(view.tabs, None);
    assert_eq!(view.active_sort_by, SortKey::Completed);
    assert_eq!(ids(&view.scope_tasks), vec!["done-1", "done-2"]);
    assert!(view.flat_mode);
    assert_eq!(ids(&view.flat_tasks), vec!["done-2", "done-1"]);
    assert!(view.groups.is_empty());
}

// web test: "可切换为按到期时间排序（到期日降序）"
#[test]
fn completed_view_can_sort_by_due_descending() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Completed;
        input.completed_sort_by = SortKey::Due;
    });
    assert_eq!(view.active_sort_by, SortKey::Due);
    assert_eq!(ids(&view.flat_tasks), vec!["done-1", "done-2"]);
    assert_eq!(
        ids(&view.flat_tasks),
        ids(&sort_done_tasks(&view.scope_tasks, SortKey::Due))
    );
}

// describe("具体清单视图")
// web test: "只包含该清单的未完成待办"
#[test]
fn specific_list_view_contains_only_open_tasks_of_that_list() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.active_list_id = Some("work"));

    assert_eq!(view.view_label, "工作");
    assert!(view.is_specific_list_view);
    assert_eq!(view.default_list_for_add, Some("work"));
    assert!(view.show_overdue_date);
    assert!(view.tabs_enabled);
    assert!(view.grouping_enabled);
    assert_eq!(
        ids(&view.scope_tasks),
        vec!["overdue-1", "today-1", "unscheduled-1"]
    );
    let summary: Vec<(TabId, usize)> = view
        .tabs
        .as_ref()
        .unwrap()
        .iter()
        .map(|tab| (tab.id, tab.count))
        .collect();
    assert_eq!(
        summary,
        vec![
            (TabId::All, 3),
            (TabId::Overdue, 1),
            (TabId::Today, 1),
            (TabId::Unscheduled, 1),
        ]
    );
}

// web test: "按清单分组降级为按时间分组，其它分组保留"
#[test]
fn list_grouping_degrades_to_time_inside_a_specific_list() {
    let data = full_data();
    let effective = |group_by| {
        view_with(&data, TODAY, |input| {
            input.active_list_id = Some("work");
            input.group_by = group_by;
        })
        .effective_group_by
    };
    assert_eq!(effective(GroupBy::List), GroupBy::Time);
    assert_eq!(effective(GroupBy::Priority), GroupBy::Priority);
    assert_eq!(effective(GroupBy::Time), GroupBy::Time);
    assert_eq!(effective(GroupBy::None), GroupBy::None);
}

// web test: "分组新建待办默认带入当前清单"
#[test]
fn group_add_defaults_include_current_list() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.active_list_id = Some("work"));
    let today_group = view
        .groups
        .iter()
        .find(|group| group.id == "today")
        .expect("today group exists");
    assert_eq!(
        today_group.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: Some(Some(TODAY.to_string())),
            list_id: Some("work".to_string()),
            priority: None,
        })
    );
    assert_eq!(
        today_group.drop_update,
        Some(TaskGroupDropUpdate {
            due_date: Some(Some(TODAY.to_string())),
            ..TaskGroupDropUpdate::default()
        })
    );
}
