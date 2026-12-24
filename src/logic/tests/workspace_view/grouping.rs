use super::helpers::{TODAY, full_data, group_ids, ids, lists, view_with};
use crate::logic::workspace_data::{AppData, GroupBy, TabId, TaskPriority, ViewMode};
use crate::logic::workspace_view::{TaskGroupAddDefaults, TaskGroupDropUpdate};

// describe("按优先级分组")
// web test: "列出 P1–P4，并带入优先级与清单默认值"
#[test]
fn priority_grouping_lists_p1_to_p4_with_defaults() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.group_by = GroupBy::Priority);
    let summary: Vec<(&str, &str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.label.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("priority-p1", "P1", 2),
            ("priority-p2", "P2", 1),
            ("priority-p3", "P3", 1),
            ("priority-p4", "P4", 1),
        ]
    );
    let p1 = &view.groups[0];
    assert_eq!(ids(&p1.tasks), vec!["overdue-1", "today-2"]);
    assert_eq!(
        p1.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: None,
            list_id: None,
            priority: Some(TaskPriority::P1),
        })
    );
    assert_eq!(
        p1.drop_update,
        Some(TaskGroupDropUpdate {
            priority: Some(TaskPriority::P1),
            ..TaskGroupDropUpdate::default()
        })
    );
    assert_eq!(p1.allow_add, Some(true));
}

// web test: "带 tab 筛选时只统计当前 tab 下的待办，列表模式隐藏空分组"
#[test]
fn priority_grouping_respects_tab_and_hides_empty_groups_in_list_mode() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::Priority;
        input.active_tab = TabId::Overdue;
    });
    let summary: Vec<(&str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(summary, vec![("priority-p1", 1)]);
    let p1 = &view.groups[0];
    assert_eq!(ids(&p1.tasks), vec!["overdue-1"]);
    assert_eq!(
        p1.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: None,
            list_id: None,
            priority: Some(TaskPriority::P1),
        })
    );
}

// web test: "看板模式保留空的优先级列"
#[test]
fn board_mode_keeps_empty_priority_columns() {
    let full = full_data();
    let data = AppData {
        lists: lists(),
        tasks: full
            .tasks
            .iter()
            .filter(|task| task.priority != TaskPriority::P3)
            .cloned()
            .collect(),
    };
    let view = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::Priority;
        input.view_mode = ViewMode::Board;
    });
    assert_eq!(
        group_ids(&view.groups),
        vec!["priority-p1", "priority-p2", "priority-p3", "priority-p4"]
    );
    let p3 = view
        .groups
        .iter()
        .find(|group| group.id == "priority-p3")
        .unwrap();
    assert!(p3.tasks.is_empty());
}

// describe("按清单分组")
// web test: "在「全部」中按清单分组，并带入清单默认值"
#[test]
fn list_grouping_in_all_view_carries_list_defaults() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.group_by = GroupBy::List);
    let summary: Vec<(&str, &str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.label.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(
        summary,
        vec![("list-work", "工作", 3), ("list-life", "生活", 2)]
    );
    let work = &view.groups[0];
    assert_eq!(
        ids(&work.tasks),
        vec!["overdue-1", "today-1", "unscheduled-1"]
    );
    assert_eq!(
        work.add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: None,
            list_id: Some("work".to_string()),
            priority: None,
        })
    );
    assert_eq!(
        work.drop_update,
        Some(TaskGroupDropUpdate {
            list_id: Some("work".to_string()),
            ..TaskGroupDropUpdate::default()
        })
    );
    assert_eq!(work.allow_add, Some(true));
}

// web test: "列表模式隐藏当前筛选下没有待办的清单，看板模式保留全部清单列"
#[test]
fn list_mode_hides_empty_lists_while_board_keeps_all_columns() {
    let data = full_data();
    let list_view = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::List;
        input.active_tab = TabId::Overdue;
    });
    let summary: Vec<(&str, usize)> = list_view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(summary, vec![("list-work", 1)]);

    let board_view = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::List;
        input.active_tab = TabId::Overdue;
        input.view_mode = ViewMode::Board;
    });
    let summary: Vec<(&str, usize)> = board_view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(summary, vec![("list-work", 1), ("list-life", 0)]);
}

// web test: "具体清单视图选择按清单分组时降级为按时间分组，不生成清单列"
#[test]
fn specific_list_degrades_list_grouping_to_time_without_list_columns() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_list_id = Some("work");
        input.group_by = GroupBy::List;
    });
    assert_eq!(view.effective_group_by, GroupBy::Time);
    let summary: Vec<(&str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(
        summary,
        vec![("overdue", 1), ("today", 1), ("unscheduled", 1)]
    );
    assert!(
        !view
            .groups
            .iter()
            .any(|group| group.id.starts_with("list-"))
    );
}
