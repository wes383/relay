use super::helpers::{TODAY, full_data, group_ids, ids, lists, view_with};
use crate::logic::workspace_data::{AppData, GroupBy, NavId, SortKey, TabId, ViewMode, sort_tasks};
use crate::logic::workspace_view::TaskGroupAddDefaults;

// describe("不分组与平铺排序")
// web test: "列表视图 + 不分组：平铺当前 tab 的待办并全局排序"
#[test]
fn list_view_without_grouping_flattens_and_sorts_current_tab() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.group_by = GroupBy::None);
    assert!(view.flat_mode);
    assert!(view.groups.is_empty());
    assert_eq!(
        ids(&view.flat_tasks),
        vec![
            "overdue-1",
            "today-1",
            "today-2",
            "upcoming-1",
            "unscheduled-1"
        ]
    );

    let overdue_only = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::None;
        input.active_tab = TabId::Overdue;
    });
    assert_eq!(ids(&overdue_only.flat_tasks), vec!["overdue-1"]);

    let by_title = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::None;
        input.sort_by = SortKey::Title;
    });
    assert_eq!(
        ids(&by_title.flat_tasks),
        ids(&sort_tasks(&view.scope_tasks, SortKey::Title))
    );
}

// web test: "按标题排序但仍是时间分组时不平铺，分组内按标题排序"
#[test]
fn title_sort_inside_time_grouping_stays_grouped() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.sort_by = SortKey::Title);
    assert!(!view.flat_mode);
    assert!(view.flat_tasks.is_empty());
    assert_eq!(view.groups.len(), 4);
    for group in &view.groups {
        assert_eq!(
            ids(&group.tasks),
            ids(&sort_tasks(&group.tasks, SortKey::Title))
        );
    }
}

// web test: "今天视图不分组时按筛选后的待办平铺"
#[test]
fn today_view_without_grouping_flattens_filtered_tasks() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.group_by = GroupBy::None;
        input.active_tab = TabId::Today;
    });
    assert!(view.flat_mode);
    assert!(view.groups.is_empty());
    assert_eq!(ids(&view.flat_tasks), vec!["today-1", "today-2"]);
}

// web test: "今天视图选择不支持的排序时仍保持时间分组"
#[test]
fn today_view_keeps_time_grouping_for_unsupported_sort() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.sort_by = SortKey::Title;
    });
    assert!(view.grouping_enabled);
    assert_eq!(view.effective_group_by, GroupBy::Time);
    assert!(!view.flat_mode);
    assert_eq!(
        group_ids(&view.groups),
        vec!["today-page-overdue", "today-page-today"]
    );
}

// web test: "看板 + 不分组只显示一列「全部」"
#[test]
fn board_without_grouping_shows_single_all_column() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::None;
        input.view_mode = ViewMode::Board;
    });
    assert!(!view.flat_mode);
    assert!(view.flat_tasks.is_empty());
    assert_eq!(view.groups.len(), 1);
    assert_eq!(view.groups[0].id, "board-all");
    assert_eq!(view.groups[0].label, "全部");
    assert_eq!(ids(&view.groups[0].tasks), ids(&view.scope_tasks));
    assert_eq!(view.groups[0].allow_add, Some(true));
    assert_eq!(
        view.groups[0].add_defaults,
        Some(TaskGroupAddDefaults {
            due_date: None,
            list_id: None,
            priority: None,
        })
    );

    let tabbed = view_with(&data, TODAY, |input| {
        input.group_by = GroupBy::None;
        input.view_mode = ViewMode::Board;
        input.active_tab = TabId::Overdue;
    });
    assert_eq!(ids(&tabbed.groups[0].tasks), vec!["overdue-1"]);
}

// describe("看板视图 · 按时间分组")
// web test: "空分组列按规则保留或隐藏"
#[test]
fn board_time_columns_keep_or_hide_empty_groups_by_rule() {
    let full = full_data();
    let data = AppData {
        lists: lists(),
        tasks: full
            .tasks
            .iter()
            .filter(|task| task.id == "today-1" || task.id == "today-2" || task.id == "done-1")
            .cloned()
            .collect(),
    };
    let view = view_with(&data, TODAY, |input| input.view_mode = ViewMode::Board);
    assert_eq!(view.effective_view_mode, ViewMode::Board);
    assert_eq!(group_ids(&view.groups), vec!["today", "upcoming"]);
    assert!(view.groups[1].tasks.is_empty());
    assert_eq!(ids(&view.groups[0].tasks), vec!["today-1", "today-2"]);
}

// web test: "有逾期待办与未安排待办时显示对应列"
#[test]
fn board_time_columns_show_overdue_and_unscheduled_when_present() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.view_mode = ViewMode::Board);
    let summary: Vec<(&str, usize)> = view
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.tasks.len()))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("overdue", 1),
            ("today", 2),
            ("upcoming", 1),
            ("unscheduled", 1),
        ]
    );
}
