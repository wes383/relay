mod candidates;
mod completed_list;
mod flags;
mod flat_board;
mod grouping;
mod helpers;
mod tabs;
mod today;

use crate::logic::workspace_data::{GroupBy, SortKey, TabId, ViewMode};
use crate::logic::workspace_view::{TaskGroupAddDefaults, TaskGroupDropUpdate};
use helpers::{TODAY, full_data, ids, view_with};

// describe("我的待办 · 默认列表视图")
// web test: "派生基础字段"
#[test]
fn derives_base_fields() {
    let data = full_data();
    let view = view_with(&data, TODAY, |_| {});

    assert_eq!(view.lists_by_id.len(), 2);
    assert_eq!(view.lists_by_id.get("work").unwrap().name, "工作");
    assert_eq!(
        ids(&view.scope_tasks),
        vec![
            "overdue-1",
            "today-1",
            "today-2",
            "upcoming-1",
            "unscheduled-1"
        ]
    );
    assert_eq!(view.view_label, "全部");
    assert!(!view.is_completed_view);
    assert!(!view.is_today_view);
    assert!(view.show_overdue_date);
    assert!(!view.list_only);
    assert_eq!(view.effective_view_mode, ViewMode::List);
    assert!(view.tabs_enabled);
    assert_eq!(view.active_sort_by, SortKey::Due);
    assert_eq!(view.default_list_for_add, None);
    assert!(!view.is_specific_list_view);
    assert!(view.grouping_enabled);
    assert_eq!(view.effective_group_by, GroupBy::Time);
}

// web test: "四个时间分类"
#[test]
fn derives_four_time_buckets() {
    let data = full_data();
    let view = view_with(&data, TODAY, |_| {});

    assert_eq!(ids(&view.scoped_overdue), vec!["overdue-1"]);
    assert_eq!(ids(&view.scoped_today), vec!["today-1", "today-2"]);
    assert_eq!(ids(&view.scoped_upcoming), vec!["upcoming-1"]);
    assert_eq!(ids(&view.scoped_unscheduled), vec!["unscheduled-1"]);
    assert_eq!(view.visible_tab, TabId::All);
    assert_eq!(view.today_tab_active, TabId::All);
    assert!(!view.should_reset_active_tab);
}

// web test: "筛选 tab 与计数"
#[test]
fn builds_tabs_with_counts() {
    let data = full_data();
    let view = view_with(&data, TODAY, |_| {});
    let tabs = view.tabs.as_ref().expect("tabs present");
    let summary: Vec<(TabId, &str, usize, bool)> = tabs
        .iter()
        .map(|tab| (tab.id, tab.label.as_str(), tab.count, tab.active))
        .collect();
    assert_eq!(
        summary,
        vec![
            (TabId::All, "全部", 5, true),
            (TabId::Overdue, "已逾期", 1, false),
            (TabId::Today, "今天", 2, false),
            (TabId::Upcoming, "接下来", 1, false),
            (TabId::Unscheduled, "未安排", 1, false),
        ]
    );
}

// web test: "按时间分组的列表视图只保留非空分组"
#[test]
fn time_grouped_list_view_keeps_only_non_empty_groups() {
    let data = full_data();
    let view = view_with(&data, TODAY, |_| {});

    assert!(!view.flat_mode);
    assert!(view.flat_tasks.is_empty());
    let summary: Vec<(&str, &str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.label.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("overdue", "已逾期", 1),
            ("today", "今天", 2),
            ("upcoming", "接下来", 1),
            ("unscheduled", "未安排", 1),
        ]
    );

    let overdue = &view.groups[0];
    let today_group = &view.groups[1];
    let upcoming = &view.groups[2];
    let unscheduled = &view.groups[3];
    assert_eq!(
        overdue.drop_update,
        Some(TaskGroupDropUpdate {
            due_date: Some(Some("2026-12-21".to_string())),
            ..TaskGroupDropUpdate::default()
        })
    );
    assert_eq!(overdue.allow_add, None);
    assert!(overdue.accepts_drop(&data.tasks[0]));
    assert!(!overdue.accepts_drop(&data.tasks[1]));
    assert_eq!(
        today_group.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: Some(Some(TODAY.to_string())),
            list_id: None,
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
    assert_eq!(
        upcoming.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: Some(Some("2026-12-23".to_string())),
            list_id: None,
            priority: None,
        })
    );
    assert_eq!(
        upcoming.drop_update,
        Some(TaskGroupDropUpdate {
            due_date: Some(Some("2026-12-23".to_string())),
            ..TaskGroupDropUpdate::default()
        })
    );
    assert_eq!(
        unscheduled.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: Some(None),
            list_id: None,
            priority: None,
        })
    );
    assert_eq!(
        unscheduled.drop_update,
        Some(TaskGroupDropUpdate {
            due_date: Some(None),
            ..TaskGroupDropUpdate::default()
        })
    );
    assert_eq!(unscheduled.allow_add, Some(true));
}
