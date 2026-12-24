use super::helpers::{TODAY, full_data, group_ids, ids, lists, view_with};
use crate::logic::workspace_data::{AppData, NavId, TabId, ViewMode};

#[test]
fn today_view_allows_board_and_calendar_modes() {
    let data = full_data();
    let board = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.view_mode = ViewMode::Board;
    });
    assert!(!board.list_only);
    assert_eq!(board.effective_view_mode, ViewMode::Board);
    let calendar = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.view_mode = ViewMode::Calendar;
    });
    assert!(!calendar.list_only);
    assert_eq!(calendar.effective_view_mode, ViewMode::Calendar);
}

// describe("今天视图")
// web test: "范围只包含今天到期与已逾期的未完成待办"
#[test]
fn today_scope_contains_due_today_and_overdue_open_tasks() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.active_nav = NavId::Today);

    assert_eq!(view.view_label, "今天");
    assert!(view.is_today_view);
    assert!(!view.is_completed_view);
    assert!(view.show_overdue_date);
    assert!(!view.tabs_enabled);
    assert!(view.grouping_enabled);
    assert_eq!(
        ids(&view.scope_tasks),
        vec!["overdue-1", "today-1", "today-2"]
    );
    assert_eq!(ids(&view.scoped_today), vec!["today-1", "today-2"]);
}

// web test: "存在逾期项时提供全部 / 已逾期 / 今天三个 tab"
#[test]
fn today_view_shows_three_tabs_when_overdue_exists() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| input.active_nav = NavId::Today);
    let tabs = view.tabs.as_ref().expect("tabs present");
    let summary: Vec<(TabId, usize, &str)> = tabs
        .iter()
        .map(|tab| (tab.id, tab.count, tab.label.as_str()))
        .collect();
    assert_eq!(
        summary,
        vec![
            (TabId::All, 3, "全部"),
            (TabId::Overdue, 1, "已逾期"),
            (TabId::Today, 2, "今天"),
        ]
    );
    assert_eq!(view.today_tab_active, TabId::All);
    assert!(!view.should_reset_active_tab);
    assert_eq!(
        ids(&view.today_filtered_tasks),
        vec!["overdue-1", "today-1", "today-2"]
    );
    assert_eq!(
        group_ids(&view.groups),
        vec!["today-page-overdue", "today-page-today"]
    );
    assert_eq!(view.groups[1].label, "12月22日 星期二");
    assert_eq!(view.groups[1].collapsible, Some(false));
    assert_eq!(view.groups[1].allow_add, Some(true));
}

// web test: "今天视图切换到已逾期 / 今天 tab"
#[test]
fn today_view_switches_to_overdue_and_today_tabs() {
    let data = full_data();

    let overdue_tab = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::Overdue;
    });
    assert_eq!(overdue_tab.today_tab_active, TabId::Overdue);
    assert_eq!(overdue_tab.visible_tab, TabId::Overdue);
    assert!(!overdue_tab.should_reset_active_tab);
    assert_eq!(ids(&overdue_tab.today_filtered_tasks), vec!["overdue-1"]);
    assert_eq!(group_ids(&overdue_tab.groups), vec!["today-page-overdue"]);
    assert!(
        overdue_tab
            .tabs
            .as_ref()
            .unwrap()
            .iter()
            .find(|tab| tab.id == TabId::Overdue)
            .unwrap()
            .active
    );

    let today_tab = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::Today;
    });
    assert_eq!(today_tab.today_tab_active, TabId::Today);
    assert!(!today_tab.should_reset_active_tab);
    assert_eq!(
        ids(&today_tab.today_filtered_tasks),
        vec!["today-1", "today-2"]
    );
    assert_eq!(group_ids(&today_tab.groups), vec!["today-page-today"]);
    assert!(
        today_tab
            .tabs
            .as_ref()
            .unwrap()
            .iter()
            .find(|tab| tab.id == TabId::Today)
            .unwrap()
            .active
    );
}

// web test: "今天视图不存在其它 tab：跨视图残留的 activeTab 会被重置"
#[test]
fn today_view_resets_tabs_that_do_not_exist_there() {
    let data = full_data();
    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::Upcoming;
    });
    assert_eq!(view.today_tab_active, TabId::All);
    assert!(view.should_reset_active_tab);
    assert_eq!(
        ids(&view.today_filtered_tasks),
        vec!["overdue-1", "today-1", "today-2"]
    );
    assert_eq!(
        group_ids(&view.groups),
        vec!["today-page-overdue", "today-page-today"]
    );
}

// web test: "没有逾期待办时：tab 栏隐藏，全部展示今天分组"
#[test]
fn today_view_without_overdue_hides_tabs_and_shows_today_group() {
    let full = full_data();
    let data = AppData {
        lists: lists(),
        tasks: full
            .tasks
            .iter()
            .filter(|task| task.id != "overdue-1")
            .cloned()
            .collect(),
    };

    let view = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::All;
    });
    assert_eq!(view.tabs, None);
    assert_eq!(view.today_tab_active, TabId::All);
    assert_eq!(ids(&view.today_filtered_tasks), vec!["today-1", "today-2"]);
    assert_eq!(group_ids(&view.groups), vec!["today-page-today"]);
    assert!(!view.should_reset_active_tab);

    let today_tab = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::Today;
    });
    assert_eq!(today_tab.today_tab_active, TabId::Today);
    assert!(!today_tab.should_reset_active_tab);
    assert_eq!(
        ids(&today_tab.today_filtered_tasks),
        vec!["today-1", "today-2"]
    );

    let stale_overdue = view_with(&data, TODAY, |input| {
        input.active_nav = NavId::Today;
        input.active_tab = TabId::Overdue;
    });
    assert_eq!(stale_overdue.today_tab_active, TabId::All);
    assert!(stale_overdue.should_reset_active_tab);
    assert_eq!(
        ids(&stale_overdue.today_filtered_tasks),
        vec!["today-1", "today-2"]
    );
    assert_eq!(group_ids(&stale_overdue.groups), vec!["today-page-today"]);
}

// web test: "今天视图全部为空时不生成分组"
#[test]
fn today_view_with_no_tasks_has_no_groups() {
    let full = full_data();
    let data = AppData {
        lists: lists(),
        tasks: full
            .tasks
            .iter()
            .filter(|task| task.id != "today-1" && task.id != "today-2" && task.id != "overdue-1")
            .cloned()
            .collect(),
    };
    let view = view_with(&data, TODAY, |input| input.active_nav = NavId::Today);
    assert!(ids(&view.scope_tasks).is_empty());
    assert!(ids(&view.today_filtered_tasks).is_empty());
    assert!(view.groups.is_empty());
}
