//! Task group construction for the derived workspace view.

use super::{
    DropPolicy, TaskGroupAddDefaults, TaskGroupDropUpdate, TaskGroupView, all_label, tab_label,
};
use crate::logic::date_format::{DateFieldOrder, DateWithWeekdayOptions, format_date_with_weekday};
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{
    AppData, GroupBy, SortKey, TabId, Task, TaskPriority, ViewMode, add_days, get_priority_options,
    sort_tasks, sort_tasks_owned,
};

pub(super) struct GroupBuildContext<'data, 's> {
    pub data: &'data AppData,
    pub locale: Locale,
    pub date_order: DateFieldOrder,
    pub today: &'data str,
    pub active_list_id: Option<&'data str>,
    pub default_list_for_add: Option<&'data str>,
    pub is_today_view: bool,
    pub effective_group_by: GroupBy,
    pub effective_view_mode: ViewMode,
    pub tabs_enabled: bool,
    pub visible_tab: TabId,
    pub active_sort_by: SortKey,
    pub today_tab_active: TabId,
    pub scoped_overdue: &'s [&'data Task],
    pub scoped_today: &'s [&'data Task],
    pub scoped_upcoming: &'s [&'data Task],
    pub scoped_unscheduled: &'s [&'data Task],
    pub tab_scoped_tasks: &'s [&'data Task],
    pub today_filtered_tasks: &'s [&'data Task],
}

fn drop_update_due(due_date: Option<String>) -> Option<TaskGroupDropUpdate> {
    Some(TaskGroupDropUpdate {
        due_date: Some(due_date),
        ..TaskGroupDropUpdate::default()
    })
}

fn default_group<'a>(
    id: impl Into<String>,
    label: impl Into<String>,
    tasks: Vec<&'a Task>,
    allow_add: bool,
    add_defaults: TaskGroupAddDefaults,
    drop_update: Option<TaskGroupDropUpdate>,
) -> TaskGroupView<'a> {
    TaskGroupView {
        id: id.into(),
        label: label.into(),
        tasks,
        allow_add: Some(allow_add),
        collapsible: None,
        add_defaults: Some(add_defaults),
        drop_update,
        accept_drop: None,
    }
}

pub(super) fn build_groups<'data, 's>(
    context: &GroupBuildContext<'data, 's>,
) -> Vec<TaskGroupView<'data>> {
    let locale = context.locale;
    let today = context.today;
    let sort_by = context.active_sort_by;

    let overdue_group = || TaskGroupView {
        id: "overdue".to_string(),
        label: tab_label(locale, TabId::Overdue).to_string(),
        tasks: sort_tasks(context.scoped_overdue, sort_by),
        allow_add: None,
        collapsible: None,
        add_defaults: None,
        drop_update: drop_update_due(Some(add_days(today, -1))),
        accept_drop: Some(DropPolicy::OverdueBefore {
            today: today.to_string(),
        }),
    };
    let today_group = || {
        default_group(
            "today",
            tab_label(locale, TabId::Today),
            sort_tasks(context.scoped_today, sort_by),
            true,
            TaskGroupAddDefaults {
                due_date: Some(Some(today.to_string())),
                list_id: context.default_list_for_add.map(str::to_string),
                priority: None,
            },
            drop_update_due(Some(today.to_string())),
        )
    };
    let upcoming_group = || {
        let tomorrow = add_days(today, 1);
        default_group(
            "upcoming",
            tab_label(locale, TabId::Upcoming),
            sort_tasks(context.scoped_upcoming, sort_by),
            true,
            TaskGroupAddDefaults {
                due_date: Some(Some(tomorrow.clone())),
                list_id: context.default_list_for_add.map(str::to_string),
                priority: None,
            },
            drop_update_due(Some(tomorrow)),
        )
    };
    let unscheduled_group = || {
        default_group(
            "unscheduled",
            tab_label(locale, TabId::Unscheduled),
            sort_tasks(context.scoped_unscheduled, sort_by),
            true,
            TaskGroupAddDefaults {
                due_date: Some(None),
                list_id: context.default_list_for_add.map(str::to_string),
                priority: None,
            },
            drop_update_due(None),
        )
    };

    if context.is_today_view && context.effective_group_by == GroupBy::Time {
        if context.today_filtered_tasks.is_empty() {
            return Vec::new();
        }
        let page_overdue = || TaskGroupView {
            id: "today-page-overdue".to_string(),
            ..overdue_group()
        };
        let page_today = || TaskGroupView {
            id: "today-page-today".to_string(),
            label: format_date_with_weekday(
                today,
                locale,
                context.date_order,
                DateWithWeekdayOptions::default(),
            ),
            collapsible: Some(false),
            ..today_group()
        };
        if context.today_tab_active == TabId::Overdue {
            vec![page_overdue()]
        } else if context.today_tab_active == TabId::Today {
            vec![page_today()]
        } else {
            let mut result = Vec::new();
            if !context.scoped_overdue.is_empty() {
                result.push(page_overdue());
            }
            result.push(page_today());
            result
        }
    } else if context.tabs_enabled || context.is_today_view {
        let mut groups = match context.effective_group_by {
            GroupBy::Priority => priority_groups(context),
            GroupBy::List => list_groups(context),
            GroupBy::None => {
                if context.effective_view_mode == ViewMode::Board {
                    vec![default_group(
                        "board-all",
                        all_label(locale),
                        sort_tasks(context.tab_scoped_tasks, sort_by),
                        true,
                        TaskGroupAddDefaults {
                            due_date: context.is_today_view.then(|| Some(today.to_string())),
                            list_id: context.default_list_for_add.map(str::to_string),
                            priority: None,
                        },
                        None,
                    )]
                } else {
                    Vec::new()
                }
            }
            GroupBy::Time => {
                if !context.tabs_enabled {
                    Vec::new()
                } else {
                    match context.visible_tab {
                        TabId::All => {
                            vec![
                                overdue_group(),
                                today_group(),
                                upcoming_group(),
                                unscheduled_group(),
                            ]
                        }
                        TabId::Overdue => vec![overdue_group()],
                        TabId::Today => vec![today_group()],
                        TabId::Upcoming => vec![upcoming_group()],
                        TabId::Unscheduled => vec![unscheduled_group()],
                    }
                }
            }
        };

        if context.effective_view_mode == ViewMode::List {
            groups.retain(|group| !group.tasks.is_empty());
        } else {
            groups.retain(|group| {
                (group.id != "overdue" && group.id != "unscheduled") || !group.tasks.is_empty()
            });
        }
        groups
    } else {
        Vec::new()
    }
}

fn priority_groups<'data, 's>(context: &GroupBuildContext<'data, 's>) -> Vec<TaskGroupView<'data>> {
    let today = context.today;
    let sort_by = context.active_sort_by;
    let default_list = context.default_list_for_add.map(str::to_string);
    get_priority_options(context.locale)
        .into_iter()
        .map(|option| {
            let id: TaskPriority = option.id;
            let tasks: Vec<&'data Task> = context
                .tab_scoped_tasks
                .iter()
                .copied()
                .filter(|task| task.priority == id)
                .collect();
            default_group(
                format!("priority-{}", id.id()),
                option.label,
                sort_tasks_owned(tasks, sort_by),
                true,
                TaskGroupAddDefaults {
                    due_date: context.is_today_view.then(|| Some(today.to_string())),
                    list_id: default_list.clone(),
                    priority: Some(id),
                },
                Some(TaskGroupDropUpdate {
                    priority: Some(id),
                    ..TaskGroupDropUpdate::default()
                }),
            )
        })
        .collect()
}

fn list_groups<'data, 's>(context: &GroupBuildContext<'data, 's>) -> Vec<TaskGroupView<'data>> {
    let today = context.today;
    let sort_by = context.active_sort_by;
    context
        .data
        .lists
        .iter()
        .filter(|list| {
            context
                .active_list_id
                .is_none_or(|active_list_id| list.id == active_list_id)
        })
        .map(|list| {
            let tasks: Vec<&'data Task> = context
                .tab_scoped_tasks
                .iter()
                .copied()
                .filter(|task| task.list_id == list.id)
                .collect();
            default_group(
                format!("list-{}", list.id),
                list.name.clone(),
                sort_tasks_owned(tasks, sort_by),
                true,
                TaskGroupAddDefaults {
                    due_date: context.is_today_view.then(|| Some(today.to_string())),
                    list_id: Some(list.id.clone()),
                    priority: None,
                },
                Some(TaskGroupDropUpdate {
                    list_id: Some(list.id.clone()),
                    ..TaskGroupDropUpdate::default()
                }),
            )
        })
        .collect()
}
