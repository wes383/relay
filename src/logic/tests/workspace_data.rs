mod helpers;

mod formatting;
mod seed;
mod sorting;

use crate::logic::date_format::{
    DateFieldOrder, DateMonthStyle, DateWithWeekdayOptions, format_date_with_optional_year,
    format_date_with_weekday, format_full_date, format_month_day,
};
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{
    add_days, days_between, get_priority_option, is_overdue, milliseconds_until_next_midnight,
    new_id, to_date_key,
};
use chrono::NaiveDate;
use helpers::{make_task, task_with};

// describe("日期工具")
// web test: "addDays 支持跨月、跨年与闰年"
#[test]
fn add_days_handles_month_year_and_leap_year_boundaries() {
    assert_eq!(add_days("2026-12-31", 1), "2027-01-01");
    assert_eq!(add_days("2026-01-01", -1), "2025-12-31");
    assert_eq!(add_days("2028-02-28", 1), "2028-02-29");
    assert_eq!(add_days("2026-02-28", 1), "2026-03-01");
}

// web test: "daysBetween 返回相对基准日期的天数"
#[test]
fn days_between_returns_signed_day_difference() {
    assert_eq!(days_between("2026-12-22", "2026-12-22"), 0);
    assert_eq!(days_between("2026-12-23", "2026-12-22"), 1);
    assert_eq!(days_between("2026-12-21", "2026-12-22"), -1);
    assert_eq!(days_between("2027-01-01", "2026-12-22"), 10);
}

// web test: "toDateKey 使用本地日期并补零"
#[test]
fn to_date_key_uses_local_date_and_zero_pads() {
    let january = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
    let december = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    assert_eq!(to_date_key(january), "2026-01-05");
    assert_eq!(to_date_key(december), "2026-12-22");
}

// Local midnight rollover parity with `millisecondsUntilNextMidnight`.
#[test]
fn milliseconds_until_next_midnight_includes_buffer() {
    let date = NaiveDate::from_ymd_opt(2030, 1, 15).unwrap();
    let noon = crate::logic::date_key::local_timestamp_ms(date, 12, 0);
    assert_eq!(
        milliseconds_until_next_midnight(noon),
        12 * 60 * 60 * 1000 + 50
    );

    let midnight = crate::logic::date_key::local_timestamp_ms(date.succ_opt().unwrap(), 0, 0);
    assert_eq!(
        milliseconds_until_next_midnight(midnight),
        24 * 60 * 60 * 1000 + 50
    );
}

// web test: "日期格式化"
#[test]
fn date_formatting_helpers() {
    assert_eq!(
        format_month_day(
            "2026-03-08",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateMonthStyle::Short
        ),
        "3月8日"
    );
    assert_eq!(
        format_full_date(
            "2026-03-08",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateMonthStyle::Short
        ),
        "2026年3月8日"
    );
    assert_eq!(
        format_date_with_optional_year(
            "2026-03-08",
            "2026-12-22",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateMonthStyle::Short
        ),
        "3月8日"
    );
    assert_eq!(
        format_date_with_optional_year(
            "2025-03-08",
            "2026-12-22",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateMonthStyle::Short
        ),
        "2025年3月8日"
    );
    assert_eq!(
        format_date_with_weekday(
            "2026-12-22",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateWithWeekdayOptions::default()
        ),
        "12月22日 星期二"
    );
    assert_eq!(
        format_date_with_weekday(
            "2026-12-20",
            Locale::Zh,
            DateFieldOrder::Ymd,
            DateWithWeekdayOptions::default()
        ),
        "12月20日 星期日"
    );
}

// describe("isOverdue")
// web test: "未完成且到期日早于今天才算逾期"
#[test]
fn overdue_requires_open_task_due_before_today() {
    let today = "2026-12-22";
    assert!(is_overdue(
        &task_with(|task| task.due_date = Some("2026-12-21".to_string())),
        today
    ));
    assert!(!is_overdue(
        &task_with(|task| task.due_date = Some("2026-12-22".to_string())),
        today
    ));
    assert!(!is_overdue(
        &task_with(|task| task.due_date = Some("2026-12-23".to_string())),
        today
    ));
    assert!(!is_overdue(&make_task(), today));
    assert!(!is_overdue(
        &task_with(|task| {
            task.due_date = Some("2026-12-21".to_string());
            task.done = true;
        }),
        today
    ));
}

// describe("priorityOptions")
// web test: "返回对应优先级，未知值回落到最低优先级"
#[test]
fn priority_option_returns_matching_priority_and_lowest_fallback() {
    use crate::logic::workspace_data::TaskPriority;

    assert_eq!(
        get_priority_option(TaskPriority::P1, Locale::Zh).label,
        "P1"
    );
    assert_eq!(
        get_priority_option(TaskPriority::P4, Locale::Zh).description,
        "低"
    );
    // Unknown values cannot be constructed with the typed `TaskPriority` enum; invalid
    // `TaskPriority` is rejected at compile time.
    let options = crate::logic::workspace_data::get_priority_options(Locale::Zh);
    assert_eq!(options.last().unwrap().id, TaskPriority::P4);
}

// describe("newId")
// web test: "带前缀且多次生成不重复"
#[test]
fn new_id_has_prefix_and_stays_unique() {
    use std::collections::HashSet;

    let ids: HashSet<String> = (0..20).map(|_| new_id("task")).collect();
    assert_eq!(ids.len(), 20);
    assert!(ids.iter().all(|id| id.starts_with("task-")));
}
