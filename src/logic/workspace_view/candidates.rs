//! Candidate tasks used when a detail panel should stay open after navigation.

use super::WorkspaceView;
use crate::logic::workspace_data::{
    AppData, NavId, SortKey, TabId, Task, sort_done_tasks, sort_tasks,
};

pub fn get_tab_candidate_tasks<'a>(
    view: &WorkspaceView<'a>,
    tab: TabId,
    sort_by: SortKey,
) -> Vec<&'a Task> {
    match tab {
        TabId::Overdue => sort_tasks(&view.scoped_overdue, sort_by),
        TabId::Today => sort_tasks(&view.scoped_today, sort_by),
        TabId::Upcoming => sort_tasks(&view.scoped_upcoming, sort_by),
        TabId::Unscheduled => sort_tasks(&view.scoped_unscheduled, sort_by),
        TabId::All => {
            if sort_by == SortKey::Due {
                let mut result = sort_tasks(&view.scoped_overdue, sort_by);
                result.extend(sort_tasks(&view.scoped_today, sort_by));
                result.extend(sort_tasks(&view.scoped_upcoming, sort_by));
                result.extend(sort_tasks(&view.scoped_unscheduled, sort_by));
                result
            } else {
                sort_tasks(&view.scope_tasks, sort_by)
            }
        }
    }
}

fn min_by_sort<'a>(tasks: &[&'a Task], sort_by: SortKey) -> Option<&'a Task> {
    tasks.iter().copied().reduce(|best, item| {
        if crate::logic::workspace_data::compare_tasks(item, best, sort_by)
            == std::cmp::Ordering::Less
        {
            item
        } else {
            best
        }
    })
}

/// Single-task equivalent of `get_tab_candidate_tasks(...).first()` without sorting.
pub fn first_tab_candidate_task<'a>(
    view: &WorkspaceView<'a>,
    tab: TabId,
    sort_by: SortKey,
) -> Option<&'a Task> {
    match tab {
        TabId::Overdue => min_by_sort(&view.scoped_overdue, sort_by),
        TabId::Today => min_by_sort(&view.scoped_today, sort_by),
        TabId::Upcoming => min_by_sort(&view.scoped_upcoming, sort_by),
        TabId::Unscheduled => min_by_sort(&view.scoped_unscheduled, sort_by),
        TabId::All => {
            if sort_by == SortKey::Due {
                min_by_sort(&view.scoped_overdue, sort_by)
                    .or_else(|| min_by_sort(&view.scoped_today, sort_by))
                    .or_else(|| min_by_sort(&view.scoped_upcoming, sort_by))
                    .or_else(|| min_by_sort(&view.scoped_unscheduled, sort_by))
            } else {
                min_by_sort(&view.scope_tasks, sort_by)
            }
        }
    }
}

fn has_due_date(task: &Task) -> bool {
    task.due_date
        .as_deref()
        .is_some_and(|due_date| !due_date.is_empty())
}

pub fn get_nav_candidate_tasks<'a>(
    data: &'a AppData,
    nav: NavId,
    today: &str,
    sort_by: SortKey,
    completed_sort_by: SortKey,
) -> Vec<&'a Task> {
    let next_tasks: Vec<&'a Task> = match nav {
        NavId::Today => data
            .tasks
            .iter()
            .filter(|task| {
                !task.done && has_due_date(task) && task.due_date.as_deref().unwrap_or("") <= today
            })
            .collect(),
        NavId::Completed => data.tasks.iter().filter(|task| task.done).collect(),
        NavId::MyTasks => data.tasks.iter().filter(|task| !task.done).collect(),
    };
    if nav == NavId::Completed {
        sort_done_tasks(&next_tasks, completed_sort_by)
    } else {
        sort_tasks(&next_tasks, sort_by)
    }
}

pub fn get_list_candidate_tasks<'a>(
    data: &'a AppData,
    list_id: &str,
    sort_by: SortKey,
) -> Vec<&'a Task> {
    let tasks: Vec<&'a Task> = data
        .tasks
        .iter()
        .filter(|task| !task.done && task.list_id == list_id)
        .collect();
    sort_tasks(&tasks, sort_by)
}
