use crate::logic::workspace_data::{NavId, SortKey, TabId, ViewMode};
use crate::logic::workspace_view::{
    derive_workspace_view, effective_view_mode_for, is_list_only, is_today_view,
    should_reset_active_tab_for,
};

use super::helpers::{TODAY, base_input, full_data};

#[test]
fn workspace_view_borrows_tasks_without_deep_copying() {
    let data = full_data();
    let input = base_input(&data, TODAY);
    let view = derive_workspace_view(&input);

    assert!(!view.scope_tasks.is_empty());
    for borrowed in &view.scope_tasks {
        assert!(
            data.tasks
                .iter()
                .any(|owned| std::ptr::eq(owned, *borrowed)),
            "every borrowed task reference must point into data.tasks"
        );
    }
    for group in &view.groups {
        for borrowed in &group.tasks {
            assert!(
                data.tasks
                    .iter()
                    .any(|owned| std::ptr::eq(owned, *borrowed))
            );
        }
    }
    for (key, list) in &view.lists_by_id {
        assert!(
            data.lists
                .iter()
                .any(|owned| { owned.id.as_str() == *key && std::ptr::eq(owned, *list) })
        );
    }
}

#[test]
fn mode_and_today_helpers_match_full_derivation() {
    let data = full_data();
    for active_nav in [NavId::MyTasks, NavId::Today, NavId::Completed] {
        for list_id in [None, Some("work")] {
            for view_mode in [ViewMode::List, ViewMode::Board, ViewMode::Calendar] {
                let mut input = base_input(&data, TODAY);
                input.active_nav = active_nav;
                input.active_list_id = list_id;
                input.view_mode = view_mode;
                let view = derive_workspace_view(&input);
                assert_eq!(
                    is_list_only(active_nav, list_id),
                    view.list_only,
                    "{active_nav:?} {list_id:?}"
                );
                assert_eq!(is_today_view(active_nav, list_id), view.is_today_view);
                assert_eq!(
                    effective_view_mode_for(active_nav, list_id, view_mode),
                    view.effective_view_mode
                );
            }
        }
    }
}

#[test]
fn allocation_free_tab_reset_matches_full_derivation() {
    let data = full_data();
    for active_nav in [NavId::MyTasks, NavId::Today, NavId::Completed] {
        for list_id in [None, Some("work")] {
            for active_tab in [
                TabId::All,
                TabId::Overdue,
                TabId::Today,
                TabId::Upcoming,
                TabId::Unscheduled,
            ] {
                let mut input = base_input(&data, TODAY);
                input.active_nav = active_nav;
                input.active_list_id = list_id;
                input.active_tab = active_tab;
                input.sort_by = SortKey::Due;
                let expected = derive_workspace_view(&input).should_reset_active_tab;
                let actual = should_reset_active_tab_for(
                    active_nav,
                    list_id,
                    active_tab,
                    &data.tasks,
                    TODAY,
                );
                assert_eq!(
                    actual, expected,
                    "tab reset mismatch for {active_nav:?} {list_id:?} {active_tab:?}"
                );
            }
        }
    }
}
