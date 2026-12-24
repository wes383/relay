use super::helpers::{TODAY, full_data, group_ids, ids, lists, view_with};
use crate::logic::workspace_data::{AppData, TabId};

// describe("筛选 tab 与回落")
// web test: "选中已逾期 / 今天 / 接下来 / 未安排时只展示对应分组"
#[test]
fn selected_tabs_only_show_matching_groups() {
    let data = full_data();

    let overdue_view = view_with(&data, TODAY, |input| input.active_tab = TabId::Overdue);
    assert_eq!(overdue_view.visible_tab, TabId::Overdue);
    assert!(!overdue_view.should_reset_active_tab);
    assert_eq!(ids(&overdue_view.tab_scoped_tasks), vec!["overdue-1"]);
    assert_eq!(group_ids(&overdue_view.groups), vec!["overdue"]);
    assert!(
        overdue_view
            .tabs
            .as_ref()
            .unwrap()
            .iter()
            .find(|tab| tab.id == TabId::Overdue)
            .unwrap()
            .active
    );

    let today_view = view_with(&data, TODAY, |input| input.active_tab = TabId::Today);
    assert_eq!(
        ids(&today_view.tab_scoped_tasks),
        vec!["today-1", "today-2"]
    );
    assert_eq!(group_ids(&today_view.groups), vec!["today"]);

    let upcoming_view = view_with(&data, TODAY, |input| input.active_tab = TabId::Upcoming);
    assert_eq!(ids(&upcoming_view.tab_scoped_tasks), vec!["upcoming-1"]);
    assert_eq!(group_ids(&upcoming_view.groups), vec!["upcoming"]);

    let unscheduled_view = view_with(&data, TODAY, |input| input.active_tab = TabId::Unscheduled);
    assert_eq!(
        ids(&unscheduled_view.tab_scoped_tasks),
        vec!["unscheduled-1"]
    );
    assert_eq!(group_ids(&unscheduled_view.groups), vec!["unscheduled"]);
}

// web test: "空分类隐藏 tab，残留的 activeTab 回落到全部并标记重置"
#[test]
fn empty_bucket_hides_tab_and_stale_active_tab_falls_back_to_all() {
    let mut data = full_data();
    data.tasks.retain(|task| task.id != "overdue-1");
    let view = view_with(&data, TODAY, |input| input.active_tab = TabId::Overdue);

    assert_eq!(view.visible_tab, TabId::All);
    assert!(view.should_reset_active_tab);
    let tab_ids: Vec<TabId> = view
        .tabs
        .as_ref()
        .unwrap()
        .iter()
        .map(|tab| tab.id)
        .collect();
    assert_eq!(
        tab_ids,
        vec![
            TabId::All,
            TabId::Today,
            TabId::Upcoming,
            TabId::Unscheduled
        ]
    );
    assert_eq!(ids(&view.tab_scoped_tasks), ids(&view.scope_tasks));
    assert_eq!(
        group_ids(&view.groups),
        vec!["today", "upcoming", "unscheduled"]
    );
    assert!(!view.groups.iter().any(|group| group.id == "overdue"));
}

// web test: "「全部」与「今天」tab 始终显示（即使今天为空）"
#[test]
fn all_and_today_tabs_are_always_visible() {
    let full = full_data();
    let only_work: Vec<_> = full
        .tasks
        .iter()
        .filter(|task| task.id == "today-1")
        .cloned()
        .collect();
    let data = AppData {
        lists: lists(),
        tasks: only_work,
    };
    let view = view_with(&data, TODAY, |input| input.active_tab = TabId::All);
    let tab_ids: Vec<TabId> = view
        .tabs
        .as_ref()
        .unwrap()
        .iter()
        .map(|tab| tab.id)
        .collect();
    assert_eq!(tab_ids, vec![TabId::All, TabId::Today]);
    assert_eq!(
        view.tabs
            .as_ref()
            .unwrap()
            .iter()
            .find(|tab| tab.id == TabId::Today)
            .unwrap()
            .count,
        1
    );

    let tasks_without_today: Vec<_> = full
        .tasks
        .iter()
        .filter(|task| task.id != "today-1" && task.id != "today-2")
        .cloned()
        .collect();
    let data = AppData {
        lists: lists(),
        tasks: tasks_without_today,
    };
    let today_empty = view_with(&data, TODAY, |_| {});
    let summary: Vec<(TabId, usize)> = today_empty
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
            (TabId::Today, 0),
            (TabId::Upcoming, 1),
            (TabId::Unscheduled, 1),
        ]
    );
}
