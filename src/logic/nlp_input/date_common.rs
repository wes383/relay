//! Calendar arithmetic helpers shared by date and recurrence matchers.

use chrono::{Datelike, Duration, NaiveDate};

use crate::logic::date_key::weekday_sunday_zero;
use crate::logic::week_start::WeekStart;

fn wd(date: NaiveDate) -> i64 {
    i64::from(weekday_sunday_zero(date))
}

pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1).expect("valid month");
    (first_next - Duration::days(1)).day()
}

pub(crate) fn end_of_month(year: i32, month: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, days_in_month(year, month)).expect("valid end of month")
}

pub(crate) fn add_months_clamped(date: NaiveDate, months: i64) -> NaiveDate {
    let total = i64::from(date.year()) * 12 + i64::from(date.month() - 1) + months;
    let year = i32::try_from(total.div_euclid(12)).unwrap_or(date.year());
    let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(date.month());
    let day = date.day().min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or(date)
}

pub(crate) fn first_of_month_after(date: NaiveDate, months: i64) -> NaiveDate {
    let total = i64::from(date.year()) * 12 + i64::from(date.month() - 1) + months;
    let year = i32::try_from(total.div_euclid(12)).unwrap_or(date.year());
    let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(date.month());
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
}

/// First day of the calendar week containing `date`.
pub(crate) fn start_of_week(date: NaiveDate, week_start: WeekStart) -> NaiveDate {
    let offset = (wd(date) - i64::from(week_start.value())).rem_euclid(7);
    date - Duration::days(offset)
}

/// Start of next week under the user's week-start preference.
pub(crate) fn next_week_start(today: NaiveDate, week_start: WeekStart) -> NaiveDate {
    start_of_week(today, week_start) + Duration::days(7)
}

/// Nearest on/after `today` landing on `target` weekday (inclusive of today).
pub(crate) fn next_weekday_on_or_after(today: NaiveDate, target_wd: u8) -> NaiveDate {
    let offset = (i64::from(target_wd) - wd(today)).rem_euclid(7);
    today + Duration::days(offset)
}

/// Target weekday within the current week; rolls to next week when past.
pub(crate) fn weekday_in_current_week(
    today: NaiveDate,
    week_start: WeekStart,
    target_wd: u8,
) -> NaiveDate {
    let start = start_of_week(today, week_start);
    let offset = (i64::from(target_wd) - i64::from(week_start.value())).rem_euclid(7);
    let candidate = start + Duration::days(offset);
    if candidate < today {
        candidate + Duration::days(7)
    } else {
        candidate
    }
}

/// Target weekday within next calendar week.
pub(crate) fn weekday_in_next_week(
    today: NaiveDate,
    week_start: WeekStart,
    target_wd: u8,
) -> NaiveDate {
    let start = start_of_week(today, week_start) + Duration::days(7);
    let offset = (i64::from(target_wd) - i64::from(week_start.value())).rem_euclid(7);
    start + Duration::days(offset)
}

/// "This weekend" date, matching `quick_date_options::weekend_key`.
pub(crate) fn weekend_date(today: NaiveDate, week_start: WeekStart) -> NaiveDate {
    let target = if week_start == WeekStart::Sunday {
        6
    } else {
        0
    };
    let offset = (i64::from(target) - wd(today)).rem_euclid(7);
    today + Duration::days(offset)
}

/// First valid occurrence of `month/day` on or after `today` (no year given).
/// Handles Feb 29 by searching future leap years.
pub(crate) fn next_annual_date(today: NaiveDate, month: u32, day: u32) -> Option<NaiveDate> {
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    for year in today.year()..=today.year() + 8 {
        if let Some(date) = NaiveDate::from_ymd_opt(year, month, day)
            && date >= today
        {
            return Some(date);
        }
    }
    None
}

/// `month/day` on a specific year, clamped for Feb 29-style recurrence only.
pub(crate) fn clamped_date(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    let clamped = day.min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, clamped)
}

/// Add days without panicking on out-of-range offsets.
pub(crate) fn add_days(date: NaiveDate, days: i64) -> Option<NaiveDate> {
    date.checked_add_signed(Duration::days(days))
}
