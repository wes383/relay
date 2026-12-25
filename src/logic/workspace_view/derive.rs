//! Pure derivation of all display state for the workspace.

use std::collections::HashMap;

use super::flags::{in_nav_scope, is_list_only, is_today_view, tab_reset_flags};
use super::groups::{GroupBuildContext, build_groups};
use super::tabs::{TabsBuildContext, build_tabs};
use super::{
    WorkspaceView, WorkspaceViewInput, all_label, effective_group_by_for, effective_view_mode_for,
    grouping_enabled_for,
};
use crate::logic::date_format::default_date_order_for_locale;
use crate::logic::workspace_data::{
    AppData, GroupBy, ListMeta, NavId, SortKey, TabId, Task, ViewMode, get_workspace_nav,
    sort_done_tasks, sort_tasks,
};

pub fn derive_workspace_view<'a>(input: &WorkspaceViewInput<'a>) -> WorkspaceView<'a> {
    let data: &'a AppData = input.data;
    let active_list_id: Option<&'a str> = input.active_list_id;
    let active_nav = input.active_nav;
    let active_tab = input.active_tab;
    let sort_by = input.sort_by;
    let group_by = input.group_by;
    let completed_sort_by = input.completed_sort_by;
    let view_mode = input.view_mode;
    let today = input.today;
    let locale = input.locale;
    let date_order = input
        .date_order
        .unwrap_or_else(|| default_date_order_for_locale(locale));

    let lists_by_id: HashMap<&'a str, &'a ListMeta> = data
        .lists
        .iter()
        .map(|list| (list.id.as_str(), list))
        .collect();
    let completed_only = is_list_only(active_nav, active_list_id);
    let scope_tasks: Vec<&'a Task> = data
        .tasks
        .iter()
        .filter(|task| {
            if completed_only {
                task.done
            } else {
                in_nav_scope(task, active_nav, active_list_id, today)
            }
        })
        .collect();

    let active_list = active_list_id.and_then(|list_id| lists_by_id.get(list_id).copied());
    let active_nav_meta = get_workspace_nav(locale)
        .into_iter()
        .find(|item| item.id == active_nav);
    let view_label = active_list
        .map(|list| list.name.clone())
        .unwrap_or_else(|| {
            active_nav_meta
                .map(|meta| meta.label.to_string())
                .unwrap_or_else(|| all_label(locale).to_string())
        });

    let is_completed_view = completed_only;
    let today_view = is_today_view(active_nav, active_list_id);
    let show_overdue_date =
        active_list_id.is_some() || matches!(active_nav, NavId::MyTasks | NavId::Today);
    let list_only = is_completed_view;
    let effective_view_mode = effective_view_mode_for(active_nav, active_list_id, view_mode);
    let tabs_enabled = active_list_id.is_some() || active_nav == NavId::MyTasks;
    let active_sort_by = if is_completed_view {
        completed_sort_by
    } else {
        sort_by
    };

    let mut scoped_overdue = Vec::new();
    let mut scoped_today = Vec::new();
    let mut scoped_upcoming = Vec::new();
    let mut scoped_unscheduled = Vec::new();
    for &task in &scope_tasks {
        if task.done {
            continue;
        }
        let has_due = task.due_date.as_deref().is_some_and(|due| !due.is_empty());
        let due = task.due_date.as_deref().unwrap_or("");
        if has_due && due < today {
            scoped_overdue.push(task);
        }
        if task.due_date.as_deref() == Some(today) {
            scoped_today.push(task);
        }
        if has_due && due > today {
            scoped_upcoming.push(task);
        }
        if !has_due {
            scoped_unscheduled.push(task);
        }
    }

    let (today_tab_active, visible_tab, should_reset_active_tab) = tab_reset_flags(
        active_tab,
        tabs_enabled,
        today_view,
        scoped_overdue.is_empty(),
        scoped_upcoming.is_empty(),
        scoped_unscheduled.is_empty(),
    );

    let tabs = build_tabs(TabsBuildContext {
        tabs_enabled,
        is_today_view: today_view,
        locale,
        visible_tab,
        today_tab_active,
        scope_count: scope_tasks.len(),
        overdue_count: scoped_overdue.len(),
        today_count: scoped_today.len(),
        upcoming_count: scoped_upcoming.len(),
        unscheduled_count: scoped_unscheduled.len(),
    });

    let default_list_for_add = active_list_id;
    let is_specific_list_view = active_list_id.is_some();
    let grouping_enabled = grouping_enabled_for(active_nav, active_list_id);
    let effective_group_by = effective_group_by_for(active_nav, active_list_id, group_by);

    // Only today views read `today_filtered_tasks`; other views leave it empty
    // instead of cloning the full scope list on every derive.
    let today_filtered_tasks: Vec<&'a Task> = if today_view {
        if !scoped_overdue.is_empty() {
            match today_tab_active {
                TabId::Overdue => scoped_overdue.clone(),
                TabId::Today => scoped_today.clone(),
                _ => scope_tasks.clone(),
            }
        } else {
            scope_tasks.clone()
        }
    } else {
        Vec::new()
    };

    // Today's time-grouped page and the completed (flat) view never read
    // `tab_scoped_tasks`; skip the full-list copy there.
    let tab_scoped_needed =
        !is_completed_view && !(today_view && effective_group_by == GroupBy::Time);
    let tab_scoped_tasks: Vec<&'a Task> = if !tab_scoped_needed {
        Vec::new()
    } else if !tabs_enabled {
        today_filtered_tasks.clone()
    } else {
        match visible_tab {
            TabId::Overdue => scoped_overdue.clone(),
            TabId::Today => scoped_today.clone(),
            TabId::Upcoming => scoped_upcoming.clone(),
            TabId::Unscheduled => scoped_unscheduled.clone(),
            TabId::All => scope_tasks.clone(),
        }
    };

    let flat_mode = is_completed_view
        || (effective_view_mode == ViewMode::List
            && if grouping_enabled {
                effective_group_by == GroupBy::None
            } else {
                sort_by != SortKey::Due
            });
    let flat_tasks = if is_completed_view {
        sort_done_tasks(&scope_tasks, completed_sort_by)
    } else if flat_mode {
        sort_tasks(&tab_scoped_tasks, active_sort_by)
    } else {
        Vec::new()
    };

    let groups = build_groups(&GroupBuildContext {
        data,
        locale,
        date_order,
        today,
        active_list_id,
        default_list_for_add,
        is_today_view: today_view,
        effective_group_by,
        effective_view_mode,
        tabs_enabled,
        visible_tab,
        active_sort_by,
        today_tab_active,
        scoped_overdue: &scoped_overdue,
        scoped_today: &scoped_today,
        scoped_upcoming: &scoped_upcoming,
        scoped_unscheduled: &scoped_unscheduled,
        tab_scoped_tasks: &tab_scoped_tasks,
        today_filtered_tasks: &today_filtered_tasks,
    });

    WorkspaceView {
        lists_by_id,
        scope_tasks,
        view_label,
        is_completed_view,
        is_today_view: today_view,
        show_overdue_date,
        list_only,
        effective_view_mode,
        tabs_enabled,
        active_sort_by,
        scoped_overdue,
        scoped_today,
        scoped_upcoming,
        scoped_unscheduled,
        today_tab_active,
        visible_tab,
        tabs,
        default_list_for_add,
        is_specific_list_view,
        grouping_enabled,
        effective_group_by,
        today_filtered_tasks,
        tab_scoped_tasks,
        flat_mode,
        flat_tasks,
        groups,
        should_reset_active_tab,
    }
}
