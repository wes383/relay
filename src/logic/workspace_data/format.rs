//! Display formatting for due, completed, and created timestamps.

use crate::logic::date_format::{DateFieldOrder, DateMonthStyle, format_date_with_optional_year};
use crate::logic::date_key::{days_between, local_datetime_from_millis, to_date_key_local};
use crate::logic::i18n::Locale;
use crate::logic::time_format::{TimeFormatPreference, format_time_from_date};

use super::types::{Task, TaskStatus};

pub fn get_task_status(task: &Task) -> TaskStatus {
    if task.done {
        TaskStatus::Done
    } else {
        TaskStatus::Open
    }
}

pub fn is_overdue(task: &Task, today: &str) -> bool {
    !task.done
        && task
            .due_date
            .as_deref()
            .is_some_and(|due_date| !due_date.is_empty() && due_date < today)
}

fn format_clock(timestamp: i64, locale: Locale, time_format: TimeFormatPreference) -> String {
    format_time_from_date(local_datetime_from_millis(timestamp), locale, time_format)
}

fn relative_day_prefix(diff: i64, locale: Locale) -> Option<&'static str> {
    if diff == 0 {
        return Some(match locale {
            Locale::Zh => "今天",
            Locale::En => "Today",
        });
    }
    if diff == -1 {
        return Some(match locale {
            Locale::Zh => "昨天",
            Locale::En => "Yesterday",
        });
    }
    None
}

fn format_moment_short(
    timestamp: i64,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    let date_key = to_date_key_local(timestamp);
    let diff = days_between(&date_key, today);
    if let Some(prefix) = relative_day_prefix(diff, locale) {
        return format!("{prefix} {}", format_clock(timestamp, locale, time_format));
    }
    format_date_with_optional_year(&date_key, today, locale, date_order, DateMonthStyle::Short)
}

fn format_moment_long(
    timestamp: i64,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    let date_key = to_date_key_local(timestamp);
    let diff = days_between(&date_key, today);
    if let Some(prefix) = relative_day_prefix(diff, locale) {
        return format!("{prefix} {}", format_clock(timestamp, locale, time_format));
    }
    let date_label =
        format_date_with_optional_year(&date_key, today, locale, date_order, DateMonthStyle::Short);
    format!(
        "{date_label} {}",
        format_clock(timestamp, locale, time_format)
    )
}

pub fn format_completed_short(
    completed_at: Option<i64>,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    match completed_at {
        None | Some(0) => "—".to_string(),
        Some(timestamp) => format_moment_short(timestamp, today, locale, date_order, time_format),
    }
}

pub fn format_completed_long(
    completed_at: Option<i64>,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    match completed_at {
        None | Some(0) => "—".to_string(),
        Some(timestamp) => format_moment_long(timestamp, today, locale, date_order, time_format),
    }
}

pub fn format_created_short(
    created_at: i64,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    format_moment_short(created_at, today, locale, date_order, time_format)
}

pub fn format_created_long(
    created_at: i64,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    time_format: TimeFormatPreference,
) -> String {
    format_moment_long(created_at, today, locale, date_order, time_format)
}

struct DueStrings {
    no_date: &'static str,
    overdue: &'static str,
    today: &'static str,
    tomorrow: &'static str,
    yesterday: &'static str,
}

fn due_strings(locale: Locale) -> DueStrings {
    match locale {
        Locale::Zh => DueStrings {
            no_date: "未安排",
            overdue: "已逾期",
            today: "今天",
            tomorrow: "明天",
            yesterday: "昨天",
        },
        Locale::En => DueStrings {
            no_date: "No date",
            overdue: "Overdue",
            today: "Today",
            tomorrow: "Tomorrow",
            yesterday: "Yesterday",
        },
    }
}

fn optional_due(task: &Task) -> Option<&str> {
    task.due_date.as_deref().filter(|value| !value.is_empty())
}

pub fn format_due_short(
    task: &Task,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
) -> String {
    let strings = due_strings(locale);
    let Some(due_date) = optional_due(task) else {
        return strings.no_date.to_string();
    };
    let diff = days_between(due_date, today);
    let format_date = || {
        format_date_with_optional_year(due_date, today, locale, date_order, DateMonthStyle::Short)
    };

    if task.done {
        if diff == 0 {
            return strings.today.to_string();
        }
        if diff == -1 {
            return strings.yesterday.to_string();
        }
        return format_date();
    }

    if diff < 0 {
        return strings.overdue.to_string();
    }
    if diff == 0 {
        return strings.today.to_string();
    }
    if diff == 1 {
        return strings.tomorrow.to_string();
    }
    format_date()
}

pub fn format_due_long(
    task: &Task,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
) -> String {
    let strings = due_strings(locale);
    let Some(due_date) = optional_due(task) else {
        return strings.no_date.to_string();
    };
    let diff = days_between(due_date, today);
    let format_date = || {
        format_date_with_optional_year(due_date, today, locale, date_order, DateMonthStyle::Short)
    };

    if !task.done && diff < 0 {
        return format!("{} · {}", strings.overdue, format_date());
    }
    if diff == 0 {
        return strings.today.to_string();
    }
    if diff == 1 {
        return strings.tomorrow.to_string();
    }
    if task.done && diff == -1 {
        return strings.yesterday.to_string();
    }
    format_date()
}
