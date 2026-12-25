//! Allocation-free scope predicates and view/tab helpers shared by derivation
//! and lightweight `update`/`subscription` paths.

use crate::logic::workspace_data::{GroupBy, NavId, TabId, Task, ViewMode};

pub fn is_list_only(active_nav: NavId, active_list_id: Option<&str>) -> bool {
    active_list_id.is_none() && active_nav == NavId::Completed
}

pub fn is_today_view(active_nav: NavId, active_list_id: Option<&str>) -> bool {
    active_list_id.is_none() && active_nav == NavId::Today
}

pub fn effective_view_mode_for(
    active_nav: NavId,
    active_list_id: Option<&str>,
    view_mode: ViewMode,
) -> ViewMode {
    if is_list_only(active_nav, active_list_id) {
        ViewMode::List
    } else {
        view_mode
    }
}

pub fn grouping_enabled_for(active_nav: NavId, active_list_id: Option<&str>) -> bool {
    active_list_id.is_some()
        || active_nav == NavId::MyTasks
        || is_today_view(active_nav, active_list_id)
}

pub fn effective_group_by_for(
    active_nav: NavId,
    active_list_id: Option<&str>,
    group_by: GroupBy,
) -> GroupBy {
    if grouping_enabled_for(active_nav, active_list_id)
        && !(active_list_id.is_some() && group_by == GroupBy::List)
    {
        group_by
    } else {
        GroupBy::Time
    }
}

fn has_due_date(task: &Task) -> bool {
    task.due_date
        .as_deref()
        .is_some_and(|due_date| !due_date.is_empty())
}

pub(super) fn is_overdue_task(task: &Task, today: &str) -> bool {
    !task.done && has_due_date(task) && task.due_date.as_deref().unwrap_or("") < today
}

pub(super) fn is_upcoming_task(task: &Task, today: &str) -> bool {
    !task.done && has_due_date(task) && task.due_date.as_deref().unwrap_or("") > today
}

pub(super) fn is_unscheduled_task(task: &Task) -> bool {
    !task.done && !has_due_date(task)
}

pub fn in_nav_scope(
    task: &Task,
    active_nav: NavId,
    active_list_id: Option<&str>,
    today: &str,
) -> bool {
    if task.done {
        return false;
    }
    if let Some(list_id) = active_list_id {
        task.list_id == list_id
    } else if active_nav == NavId::Today {
        has_due_date(task) && task.due_date.as_deref().unwrap_or("") <= today
    } else {
        true
    }
}

pub(super) fn tab_reset_flags(
    active_tab: TabId,
    tabs_enabled: bool,
    today_view: bool,
    overdue_empty: bool,
    upcoming_empty: bool,
    unscheduled_empty: bool,
) -> (TabId, TabId, bool) {
    let today_tab_active = if today_view && active_tab == TabId::Overdue && !overdue_empty {
        TabId::Overdue
    } else if today_view && active_tab == TabId::Today {
        TabId::Today
    } else {
        TabId::All
    };
    let visible_tab = if tabs_enabled
        && ((active_tab == TabId::Overdue && overdue_empty)
            || (active_tab == TabId::Upcoming && upcoming_empty)
            || (active_tab == TabId::Unscheduled && unscheduled_empty))
    {
        TabId::All
    } else {
        active_tab
    };
    let should_reset = active_tab != TabId::All
        && ((tabs_enabled && visible_tab == TabId::All)
            || (today_view && today_tab_active == TabId::All));
    (today_tab_active, visible_tab, should_reset)
}

/// Allocation-free check used by `normalize_active_tab` so message handlers do
/// not derive the full `WorkspaceView` just to test `should_reset_active_tab`.
pub fn should_reset_active_tab_for(
    active_nav: NavId,
    active_list_id: Option<&str>,
    active_tab: TabId,
    tasks: &[Task],
    today: &str,
) -> bool {
    if active_tab == TabId::All {
        return false;
    }
    let in_scope = |task: &Task| in_nav_scope(task, active_nav, active_list_id, today);
    let has_overdue = tasks
        .iter()
        .any(|task| in_scope(task) && is_overdue_task(task, today));
    let has_upcoming = tasks
        .iter()
        .any(|task| in_scope(task) && is_upcoming_task(task, today));
    let has_unscheduled = tasks
        .iter()
        .any(|task| in_scope(task) && is_unscheduled_task(task));
    let tabs_enabled = active_list_id.is_some() || active_nav == NavId::MyTasks;
    tab_reset_flags(
        active_tab,
        tabs_enabled,
        is_today_view(active_nav, active_list_id),
        !has_overdue,
        !has_upcoming,
        !has_unscheduled,
    )
    .2
}
