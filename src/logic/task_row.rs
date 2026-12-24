//! Per-row display derivation for list view task rows.

use chrono::NaiveDate;

use super::date_format::{DateFieldOrder, DateMonthStyle, format_date_with_optional_year_on};
use super::date_key::parse_date_key;
use super::time_format::{TimeFormatPreference, format_time_value};
use super::workspace_data::{
    SortKey, Task, format_completed_short_on, format_created_short_on, format_due_short_on,
    is_overdue,
};
use super::workspace_view::WorkspaceView;
use crate::logic::i18n::Locale;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRowTimeView {
    pub show: bool,
    pub label: String,
    pub prominent: bool,
}

/// Mirrors the `timeLabel` / `timeTitle` derivation in `task-list.tsx`.
pub fn derive_task_row_time(
    task: &Task,
    view: &WorkspaceView<'_>,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> TaskRowTimeView {
    let today_date = parse_date_key(today).expect("valid date key");
    derive_task_row_time_on(
        task,
        view,
        today,
        today_date,
        locale,
        date_order,
        time_format,
    )
}

pub fn derive_task_row_time_on(
    task: &Task,
    view: &WorkspaceView<'_>,
    today: &str,
    today_date: NaiveDate,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> TaskRowTimeView {
    let overdue = is_overdue(task, today);
    let time_only = view.is_today_view && view.active_sort_by == SortKey::Due;
    let overdue_date_value = (view.show_overdue_date && overdue)
        .then_some(task.due_date.as_deref())
        .flatten()
        .filter(|value| !value.is_empty())
        .map(|value| {
            let due = parse_date_key(value).expect("valid date key");
            format_date_with_optional_year_on(
                due,
                today_date,
                locale,
                date_order,
                DateMonthStyle::Short,
            )
        });

    let formatted_due_time = if time_only || overdue_date_value.is_some() {
        format_time_value(task.due_time.as_deref(), locale, time_format)
    } else {
        String::new()
    };

    let show = if time_only {
        !formatted_due_time.is_empty() || overdue_date_value.is_some()
    } else {
        view.active_sort_by != SortKey::Title
    };

    let label = if let Some(date_value) = overdue_date_value.as_ref() {
        if time_only && !formatted_due_time.is_empty() {
            format!("{date_value} {formatted_due_time}")
        } else {
            date_value.clone()
        }
    } else if time_only {
        formatted_due_time
    } else {
        match view.active_sort_by {
            SortKey::Completed => format_completed_short_on(
                task.completed_at,
                today_date,
                locale,
                date_order,
                time_format,
            ),
            SortKey::Created => format_created_short_on(
                task.created_at,
                today_date,
                locale,
                date_order,
                time_format,
            ),
            SortKey::Title => String::new(),
            SortKey::Due => format_due_short_on(task, today_date, locale, date_order),
        }
    };

    let prominent = if time_only {
        overdue_date_value.is_some()
    } else {
        overdue && view.active_sort_by == SortKey::Due
    };

    TaskRowTimeView {
        show,
        label,
        prominent,
    }
}
