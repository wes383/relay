use super::helpers::{TODAY, full_data, ids, view_with};
use crate::logic::workspace_data::{NavId, SortKey, TabId, sort_tasks};
use crate::logic::workspace_view::{
    first_tab_candidate_task, get_list_candidate_tasks, get_nav_candidate_tasks,
    get_tab_candidate_tasks,
};

#[test]
fn first_tab_candidate_matches_sorted_candidate_head() {
    let data = full_data();
    for tab in [
        TabId::All,
        TabId::Overdue,
        TabId::Today,
        TabId::Upcoming,
        TabId::Unscheduled,
    ] {
        for sort_by in [SortKey::Due, SortKey::Title, SortKey::Created] {
            let view = view_with(&data, TODAY, |input| {
                input.active_tab = tab;
                input.sort_by = sort_by;
            });
            let expected = get_tab_candidate_tasks(&view, tab, sort_by)
                .first()
                .map(|task| task.id.as_str());
            assert_eq!(
                first_tab_candidate_task(&view, tab, sort_by).map(|task| task.id.as_str()),
                expected
            );
        }
    }
}

// describe("候选待办辅助函数")
// web test: "getTabCandidateTasks 按 tab 返回排序后的候选"
#[test]
fn tab_candidates_are_sorted_per_tab() {
    let data = full_data();
    let view = view_with(&data, TODAY, |_| {});

    assert_eq!(
        ids(&get_tab_candidate_tasks(
            &view,
            TabId::Overdue,
            SortKey::Due
        )),
        vec!["overdue-1"]
    );
    assert_eq!(
        ids(&get_tab_candidate_tasks(&view, TabId::Today, SortKey::Due)),
        vec!["today-1", "today-2"]
    );
    assert_eq!(
        ids(&get_tab_candidate_tasks(
            &view,
            TabId::Upcoming,
            SortKey::Due
        )),
        vec!["upcoming-1"]
    );
    assert_eq!(
        ids(&get_tab_candidate_tasks(
            &view,
            TabId::Unscheduled,
            SortKey::Due
        )),
        vec!["unscheduled-1"]
    );
    assert_eq!(
        ids(&get_tab_candidate_tasks(&view, TabId::All, SortKey::Due)),
        vec![
            "overdue-1",
            "today-1",
            "today-2",
            "upcoming-1",
            "unscheduled-1"
        ]
    );
    assert_eq!(
        ids(&get_tab_candidate_tasks(&view, TabId::All, SortKey::Title)),
        ids(&sort_tasks(&view.scope_tasks, SortKey::Title))
    );
}

// web test: "getNavCandidateTasks 按导航返回排序后的候选"
#[test]
fn nav_candidates_are_sorted_per_navigation() {
    let data = full_data();
    assert_eq!(
        ids(&get_nav_candidate_tasks(
            &data,
            NavId::MyTasks,
            TODAY,
            SortKey::Due,
            SortKey::Completed
        )),
        vec![
            "overdue-1",
            "today-1",
            "today-2",
            "upcoming-1",
            "unscheduled-1"
        ]
    );
    assert_eq!(
        ids(&get_nav_candidate_tasks(
            &data,
            NavId::Today,
            TODAY,
            SortKey::Due,
            SortKey::Completed
        )),
        vec!["overdue-1", "today-1", "today-2"]
    );
    assert_eq!(
        ids(&get_nav_candidate_tasks(
            &data,
            NavId::Completed,
            TODAY,
            SortKey::Due,
            SortKey::Completed
        )),
        vec!["done-2", "done-1"]
    );
    assert_eq!(
        ids(&get_nav_candidate_tasks(
            &data,
            NavId::Completed,
            TODAY,
            SortKey::Due,
            SortKey::Due
        )),
        vec!["done-1", "done-2"]
    );
}

// web test: "getListCandidateTasks 只返回该清单的未完成待办"
#[test]
fn list_candidates_only_include_open_tasks_in_that_list() {
    let data = full_data();
    assert_eq!(
        ids(&get_list_candidate_tasks(&data, "work", SortKey::Due)),
        vec!["overdue-1", "today-1", "unscheduled-1"]
    );
    assert_eq!(
        ids(&get_list_candidate_tasks(&data, "life", SortKey::Due)),
        vec!["today-2", "upcoming-1"]
    );
    assert!(ids(&get_list_candidate_tasks(&data, "missing", SortKey::Due)).is_empty());
}
