use crate::logic::date_format::{DateFieldOrder, DateMonthStyle, format_month_year};
use crate::logic::date_picker::{
    CALENDAR_DAYS, format_picker_date_label, month_grid_days, month_of, month_or_today,
    picker_weekday_header_labels, shift_month,
};
use crate::logic::i18n::Locale;
use crate::logic::week_start::WeekStart;

#[test]
fn extracts_and_normalizes_month_start() {
    assert_eq!(month_of("2026-12-23").as_deref(), Some("2026-12-01"));
    assert_eq!(month_of("bad"), None);
    assert_eq!(month_or_today("", "2026-02-14"), "2026-02-01".to_string());
    assert_eq!(
        month_or_today("2026-12-23", "2026-02-14"),
        "2026-12-01".to_string()
    );
}

#[test]
fn shifts_months_across_years() {
    assert_eq!(shift_month("2026-12-01", 1), "2027-01-01");
    assert_eq!(shift_month("2026-01-01", -1), "2025-12-01");
    assert_eq!(shift_month("2024-02-01", 1), "2024-03-01");
    assert_eq!(shift_month("invalid", 1), "invalid");
}

#[test]
fn builds_fixed_six_week_grid_for_monday_start() {
    let days = month_grid_days("2026-12-01", WeekStart::Monday);
    assert_eq!(days.len(), CALENDAR_DAYS);
    assert_eq!(days[0].date_key, "2026-11-30");
    assert!(!days[0].in_month);
    assert_eq!(days[1].date_key, "2026-12-01");
    assert_eq!(days[1].day, 1);
    assert!(days[1].in_month);
    assert_eq!(days[31].date_key, "2026-12-31");
    assert!(days[31].in_month);
    assert_eq!(days[32].date_key, "2027-01-01");
    assert!(!days[32].in_month);
    assert_eq!(days[41].date_key, "2027-01-10");
}

#[test]
fn adjusts_first_column_for_sunday_and_saturday_starts() {
    let sunday = month_grid_days("2026-12-01", WeekStart::Sunday);
    assert_eq!(sunday[0].date_key, "2026-11-29");
    assert_eq!(sunday[2].date_key, "2026-12-01");

    let saturday = month_grid_days("2026-12-01", WeekStart::Saturday);
    assert_eq!(saturday[0].date_key, "2026-11-28");
    assert_eq!(saturday[3].date_key, "2026-12-01");
}

#[test]
fn formats_month_caption_in_both_locales() {
    assert_eq!(
        format_month_year("2026-12-01", Locale::Zh, DateMonthStyle::Long),
        "2026年12月"
    );
    assert_eq!(
        format_month_year("2026-12-01", Locale::En, DateMonthStyle::Long),
        "December 2026"
    );
}

#[test]
fn picker_weekday_headers_use_single_chinese_characters() {
    assert_eq!(
        picker_weekday_header_labels(Locale::Zh, WeekStart::Monday),
        ["一", "二", "三", "四", "五", "六", "日"]
    );
    assert_eq!(
        picker_weekday_header_labels(Locale::Zh, WeekStart::Sunday),
        ["日", "一", "二", "三", "四", "五", "六"]
    );
    assert_eq!(
        picker_weekday_header_labels(Locale::En, WeekStart::Monday),
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    );
}

#[test]
fn formats_picker_trigger_label() {
    assert_eq!(
        format_picker_date_label("2026-12-23", "2026-12-23", Locale::Zh, DateFieldOrder::Ymd),
        "12月23日 周三"
    );
    assert_eq!(
        format_picker_date_label("2026-12-23", "2026-12-23", Locale::En, DateFieldOrder::Mdy),
        "Wed, Dec 23"
    );
    assert_eq!(
        format_picker_date_label("2027-01-04", "2026-12-23", Locale::En, DateFieldOrder::Mdy),
        "Mon, Jan 4, 2027"
    );
    assert_eq!(
        format_picker_date_label("", "2026-12-23", Locale::Zh, DateFieldOrder::Ymd),
        ""
    );
    assert_eq!(
        format_picker_date_label("bad", "2026-12-23", Locale::Zh, DateFieldOrder::Ymd),
        "bad"
    );
}
