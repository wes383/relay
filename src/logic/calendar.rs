//! Calendar range derivation, timeline layout, and drop-target rules.

mod drop_target;
mod timeline;

use chrono::{Datelike, Duration, NaiveDate};

use crate::logic::date_key::{format_date_key, parse_date_key, weekday_sunday_zero};
use crate::logic::week_start::WeekStart;

pub use drop_target::{
    CalendarCellKind, CalendarDropTarget, CalendarDropTime, drop_calendar_task,
    resolve_calendar_date_drop, resolve_calendar_unscheduled_drop,
};
pub use timeline::{
    MONTH_CELL_PADDING_BOTTOM, MONTH_MIN_ROW_HEIGHT, MONTH_MORE_HEIGHT,
    MONTH_WEEKDAY_HEADER_HEIGHT, TIMELINE_BLOCK_HEIGHT, TIMELINE_BLOCK_MINUTES, TIMELINE_HEIGHT,
    TIMELINE_HOUR_HEIGHT, TimelineTask, focus_minutes, focus_minutes_scoped, format_timeline_time,
    layout_timeline_refs, layout_timeline_tasks, month_row_height, month_task_limits,
    now_minutes_local, parse_timeline_time, snap_timeline_minutes, sort_calendar_tasks,
    timeline_scroll_top, timeline_time_from_height, timeline_time_from_y,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarMode {
    Month,
    Week,
    Day,
}

/// Web minimum width (`min-w-[210px]`) of the floating calendar drag card.
pub const PREVIEW_MIN_WIDTH: f32 = 210.0;

/// The floating drag card matches the dragged item's own width so wide
/// day-view blocks stay as wide as their source, without shrinking below the
/// Web 210 px minimum.
pub fn preview_card_width(source_width: f32) -> f32 {
    if source_width.is_finite() {
        source_width.max(PREVIEW_MIN_WIDTH)
    } else {
        PREVIEW_MIN_WIDTH
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthDay {
    pub date_key: String,
    pub day: u32,
    pub in_month: bool,
}

/// Returns the weeks visible in the month containing `anchor_key`, starting
/// on `week_start` and padded with adjacent-month days.
pub fn month_weeks(anchor_key: &str, week_start: WeekStart) -> Vec<Vec<MonthDay>> {
    let anchor = parse_date_key(anchor_key).expect("valid anchor date");
    let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).expect("valid month");
    let next_month = next_month_first(anchor.year(), anchor.month());
    let last = next_month - Duration::days(1);

    let leading = (weekday_sunday_zero(first) as i32 - week_start.value() as i32).rem_euclid(7);
    let trailing = (week_start.value() as i32 + 6 - weekday_sunday_zero(last) as i32).rem_euclid(7);
    let start = first - Duration::days(i64::from(leading));
    let end = last + Duration::days(i64::from(trailing));
    let total = (end - start).num_days() as usize + 1;

    let mut weeks = Vec::with_capacity(total / 7);
    let mut day = start;
    for _ in 0..(total / 7) {
        let mut week = Vec::with_capacity(7);
        for _ in 0..7 {
            week.push(MonthDay {
                date_key: format_date_key(day),
                day: day.day(),
                in_month: day.month() == anchor.month() && day.year() == anchor.year(),
            });
            day += Duration::days(1);
        }
        weeks.push(week);
    }
    weeks
}

/// Shifts the anchor by whole months, clamping the day to the target month.
pub fn shift_month_anchor(anchor_key: &str, delta: i32) -> String {
    let anchor = parse_date_key(anchor_key).expect("valid anchor date");
    let total = anchor.year() * 12 + anchor.month0() as i32 + delta;
    let year = total.div_euclid(12);
    let month0 = total.rem_euclid(12) as u32;
    let month = month0 + 1;
    let next = next_month_first(year, month);
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
    let max_day = (next - first).num_days() as u32;
    let day = anchor.day().min(max_day);
    format_date_key(NaiveDate::from_ymd_opt(year, month, day).expect("valid date"))
}

/// Shifts the anchor by the active calendar granularity.
pub fn shift_anchor(
    anchor_key: &str,
    mode: CalendarMode,
    delta: i32,
    _week_start: WeekStart,
) -> String {
    match mode {
        CalendarMode::Month => shift_month_anchor(anchor_key, delta),
        CalendarMode::Week => crate::logic::date_key::add_days(anchor_key, i64::from(delta) * 7),
        CalendarMode::Day => crate::logic::date_key::add_days(anchor_key, i64::from(delta)),
    }
}

/// Seven date keys for the week containing `anchor_key`.
pub fn week_days(anchor_key: &str, week_start: WeekStart) -> Vec<String> {
    let anchor = parse_date_key(anchor_key).expect("valid anchor date");
    let leading = (weekday_sunday_zero(anchor) as i32 - week_start.value() as i32).rem_euclid(7);
    let start = format_date_key(anchor - Duration::days(i64::from(leading)));
    (0..7)
        .map(|index| crate::logic::date_key::add_days(&start, index))
        .collect()
}

pub fn timeline_days(anchor_key: &str, mode: CalendarMode, week_start: WeekStart) -> Vec<String> {
    match mode {
        CalendarMode::Month => Vec::new(),
        CalendarMode::Week => week_days(anchor_key, week_start),
        CalendarMode::Day => vec![anchor_key.to_owned()],
    }
}

fn next_month_first(year: i32, month: u32) -> NaiveDate {
    if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).expect("valid next month")
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).expect("valid next month")
    }
}
