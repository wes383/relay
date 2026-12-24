//! Per-row display derivation for list view task rows.

use super::workspace_data::{
    SortKey, Task, format_completed_short, format_created_short, format_due_short, is_overdue,
};
use super::workspace_view::WorkspaceView;
use crate::logic::date_format::{DateFieldOrder, DateMonthStyle, format_date_with_optional_year};
use crate::logic::i18n::Locale;
use crate::logic::time_format::{TimeFormatPreference, format_time_value};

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
    let overdue = is_overdue(task, today);
    let time_only = view.is_today_view && view.active_sort_by == SortKey::Due;
    let formatted_due_time = format_time_value(task.due_time.as_deref(), locale, time_format);
    let overdue_date_value = (view.show_overdue_date && overdue)
        .then_some(task.due_date.as_deref())
        .flatten()
        .filter(|value| !value.is_empty())
        .map(|value| {
            format_date_with_optional_year(value, today, locale, date_order, DateMonthStyle::Short)
        });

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
            SortKey::Completed => {
                format_completed_short(task.completed_at, today, locale, date_order, time_format)
            }
            SortKey::Created => {
                format_created_short(task.created_at, today, locale, date_order, time_format)
            }
            SortKey::Title => String::new(),
            SortKey::Due => format_due_short(task, today, locale, date_order),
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
