//! Calendar picker helpers: month navigation, 6-week grids, and trigger labels.
//!
//! Mirrors `DatePickerPanel` / `formatPickerDateLabel` from the web app.

use chrono::{Datelike, Duration, Months, NaiveDate};

use crate::logic::date_format::{
    DateFieldOrder, DateMonthStyle, format_date_with_optional_year, format_weekday_short,
};
use crate::logic::date_key::{format_date_key, parse_date_key, weekday_sunday_zero};
use crate::logic::i18n::Locale;
use crate::logic::week_start::WeekStart;

pub const CALENDAR_DAYS: usize = 42;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarDay {
    pub date_key: String,
    pub day: u32,
    pub in_month: bool,
}

fn first_of_month(date_key: &str) -> Option<NaiveDate> {
    let date = parse_date_key(date_key.trim())?;
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1)
}

/// First day (`YYYY-MM-01`) of the month containing `date_key`.
pub fn month_of(date_key: &str) -> Option<String> {
    first_of_month(date_key).map(format_date_key)
}

/// Month start for `date_key`, falling back to the month of `today`.
pub fn month_or_today(date_key: &str, today: &str) -> String {
    month_of(date_key)
        .or_else(|| month_of(today))
        .unwrap_or_else(|| "1970-01-01".to_string())
}

/// Shift a month key by `delta` months, keeping the first day of the month.
pub fn shift_month(month_key: &str, delta: i32) -> String {
    let Some(first) = first_of_month(month_key) else {
        return month_key.to_string();
    };
    let shifted = if delta >= 0 {
        first.checked_add_months(Months::new(delta as u32))
    } else {
        first.checked_sub_months(Months::new(delta.unsigned_abs()))
    }
    .unwrap_or(first);
    format_date_key(shifted)
}

/// Six-week grid (42 days) for the month containing `month_key`.
pub fn month_grid_days(month_key: &str, week_start: WeekStart) -> Vec<CalendarDay> {
    let Some(first) = first_of_month(month_key) else {
        return Vec::new();
    };
    let first_weekday = weekday_sunday_zero(first) as i32;
    let offset = (first_weekday - week_start.value() as i32).rem_euclid(7);
    let grid_start = first - Duration::days(offset as i64);
    (0..CALENDAR_DAYS)
        .map(|index| {
            let date = grid_start + Duration::days(index as i64);
            CalendarDay {
                date_key: format_date_key(date),
                day: date.day(),
                in_month: date.year() == first.year() && date.month() == first.month(),
            }
        })
        .collect()
}

/// Weekday header labels for the calendar picker; Chinese uses single characters.
pub fn picker_weekday_header_labels(locale: Locale, week_start: WeekStart) -> Vec<String> {
    (0..7u8)
        .map(|index| {
            let weekday = (week_start.value() + index) % 7;
            let date =
                NaiveDate::from_ymd_opt(2026, 1, 4 + u32::from(weekday)).expect("valid date");
            let label = format_weekday_short(date, locale);
            if locale == Locale::Zh {
                label.trim_start_matches('周').to_string()
            } else {
                label
            }
        })
        .collect()
}

/// Compact trigger label: date without redundant year plus short weekday.
pub fn format_picker_date_label(
    date_key: &str,
    today: &str,
    locale: Locale,
    date_order: DateFieldOrder,
) -> String {
    if date_key.trim().is_empty() {
        return String::new();
    }
    let Some(date) = parse_date_key(date_key) else {
        return date_key.to_string();
    };
    let normalized = format_date_key(date);
    let date_label = format_date_with_optional_year(
        &normalized,
        today,
        locale,
        date_order,
        DateMonthStyle::Short,
    );
    let weekday = format_weekday_short(date, locale);
    match locale {
        Locale::Zh => format!("{date_label} {weekday}"),
        Locale::En => format!("{weekday}, {date_label}"),
    }
}
