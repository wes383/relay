use crate::logic::date_format::DateFieldOrder;
use crate::logic::date_key::local_timestamp_ms;
use crate::logic::i18n::Locale;
use crate::logic::time_format::{
    DEFAULT_TIME_FORMAT, TIME_FORMAT_PREFERENCES, TimeFormatPreference,
    detect_time_format_from_languages, display_hour_12, format_time_from_date, format_time_value,
    normalize_time_format, parse_clock_time, time_from_hour_12, time_picker_selected_indices,
    time_with_hour, time_with_minute, time_with_period,
};
use crate::logic::workspace_data::{format_completed_long, format_completed_short};
use chrono::NaiveDate;

// describe("时间格式")
// web test: "选项与规范化"
#[test]
fn options_and_normalization() {
    assert_eq!(
        TIME_FORMAT_PREFERENCES,
        [TimeFormatPreference::H24, TimeFormatPreference::H12]
    );
    assert_eq!(DEFAULT_TIME_FORMAT, TimeFormatPreference::H24);
    assert_eq!(
        normalize_time_format(Some("24h")),
        Some(TimeFormatPreference::H24)
    );
    assert_eq!(
        normalize_time_format(Some("12h")),
        Some(TimeFormatPreference::H12)
    );
    assert_eq!(normalize_time_format(Some("auto")), None);
    assert_eq!(normalize_time_format(Some("12")), None);
    assert_eq!(normalize_time_format(None), None);
}

// web test: "按浏览器首选语言判断默认时间格式"
#[test]
fn detects_default_time_format_from_browser_languages() {
    let detect = |languages: &[&str]| detect_time_format_from_languages(languages);
    assert_eq!(detect(&["zh-CN"]), TimeFormatPreference::H24);
    assert_eq!(detect(&["zh-TW"]), TimeFormatPreference::H12);
    assert_eq!(detect(&["en-US"]), TimeFormatPreference::H12);
    assert_eq!(detect(&["en"]), TimeFormatPreference::H12);
    assert_eq!(detect(&["en-GB"]), TimeFormatPreference::H24);
    assert_eq!(detect(&["en-AU"]), TimeFormatPreference::H12);
    assert_eq!(detect(&["en-CA"]), TimeFormatPreference::H12);
    assert_eq!(detect(&["fr-FR"]), TimeFormatPreference::H24);
    assert_eq!(detect(&["ja-JP"]), TimeFormatPreference::H24);
    assert_eq!(detect(&[]), TimeFormatPreference::H24);
}

fn zh_24h(value: Option<&str>) -> String {
    format_time_value(value, Locale::Zh, TimeFormatPreference::H24)
}

fn zh_12h(value: Option<&str>) -> String {
    format_time_value(value, Locale::Zh, TimeFormatPreference::H12)
}

fn en_12h(value: Option<&str>) -> String {
    format_time_value(value, Locale::En, TimeFormatPreference::H12)
}

// web test: "格式化时间值"
#[test]
fn formats_time_values() {
    assert_eq!(zh_24h(Some("14:05")), "14:05");
    assert_eq!(
        format_time_value(Some("14:05"), Locale::En, TimeFormatPreference::H24),
        "14:05"
    );
    assert_eq!(zh_24h(Some("00:00")), "00:00");

    assert_eq!(zh_12h(Some("14:05")), "下午2:05");
    assert_eq!(zh_12h(Some("09:00")), "上午9:00");
    assert_eq!(zh_12h(Some("00:00")), "上午12:00");
    assert_eq!(zh_12h(Some("12:30")), "下午12:30");

    assert_eq!(en_12h(Some("14:05")), "2:05 PM");
    assert_eq!(en_12h(Some("09:00")), "9:00 AM");
    assert_eq!(en_12h(Some("00:00")), "12:00 AM");
    assert_eq!(en_12h(Some("12:30")), "12:30 PM");

    assert_eq!(en_12h(Some("")), "");
    assert_eq!(zh_12h(None), "");
    assert_eq!(en_12h(Some("bad")), "bad");
}

// web test: "从 Date 格式化时间"
#[test]
fn formats_time_from_date() {
    let date = NaiveDate::from_ymd_opt(2026, 12, 22)
        .unwrap()
        .and_hms_opt(14, 5, 0)
        .unwrap();
    assert_eq!(
        format_time_from_date(date, Locale::Zh, TimeFormatPreference::H24),
        "14:05"
    );
    assert_eq!(
        format_time_from_date(date, Locale::Zh, TimeFormatPreference::H12),
        "下午2:05"
    );
    assert_eq!(
        format_time_from_date(date, Locale::En, TimeFormatPreference::H12),
        "2:05 PM"
    );
}

// web test: "完成 / 创建时间复用时间格式"
#[test]
fn completed_times_reuse_time_format() {
    let today = "2026-12-22";
    let ts = |year: i32, month: u32, day: u32, hour: u32, minute: u32| {
        local_timestamp_ms(
            NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            hour,
            minute,
        )
    };
    let today_afternoon = ts(2026, 12, 22, 14, 30);
    assert_eq!(
        format_completed_short(
            Some(today_afternoon),
            today,
            Locale::En,
            DateFieldOrder::Mdy,
            TimeFormatPreference::H12
        ),
        "Today 2:30 PM"
    );
    assert_eq!(
        format_completed_short(
            Some(today_afternoon),
            today,
            Locale::Zh,
            DateFieldOrder::Ymd,
            TimeFormatPreference::H12
        ),
        "今天 下午2:30"
    );
    assert_eq!(
        format_completed_short(
            Some(today_afternoon),
            today,
            Locale::En,
            DateFieldOrder::Mdy,
            TimeFormatPreference::H24
        ),
        "Today 14:30"
    );
    let older = ts(2025, 12, 22, 14, 30);
    assert_eq!(
        format_completed_long(
            Some(older),
            today,
            Locale::En,
            DateFieldOrder::Mdy,
            TimeFormatPreference::H12
        ),
        "Dec 22, 2025 2:30 PM"
    );
    assert_eq!(
        format_completed_long(
            Some(older),
            today,
            Locale::Zh,
            DateFieldOrder::Ymd,
            TimeFormatPreference::H24
        ),
        "2025年12月22日 14:30"
    );
}

#[test]
fn time_picker_helpers_handle_24_and_12_hour_values() {
    assert_eq!(parse_clock_time("9:05"), Some((9, 5)));
    assert_eq!(parse_clock_time("14:30"), Some((14, 30)));
    assert_eq!(parse_clock_time(""), None);
    assert_eq!(display_hour_12(0), 12);
    assert_eq!(display_hour_12(12), 12);
    assert_eq!(display_hour_12(14), 2);

    assert_eq!(time_with_hour("14:30", 9), "09:30");
    assert_eq!(time_with_hour("", 7), "07:00");
    assert_eq!(time_with_minute("14:30", 5), "14:05");
    assert_eq!(time_with_minute("", 45), "00:45");
    assert_eq!(time_from_hour_12("14:30", 12, false), "00:30");
    assert_eq!(time_from_hour_12("14:30", 12, true), "12:30");
    assert_eq!(time_from_hour_12("14:30", 3, true), "15:30");
    assert_eq!(time_from_hour_12("14:30", 3, false), "03:30");
    assert_eq!(time_with_period("14:30", false), "02:30");
    assert_eq!(time_with_period("02:30", true), "14:30");
    assert_eq!(time_with_period("", true), "12:00");
    assert_eq!(time_with_period("", false), "00:00");

    assert_eq!(
        time_picker_selected_indices("14:30", TimeFormatPreference::H24),
        (Some(14), Some(30), None)
    );
    assert_eq!(
        time_picker_selected_indices("14:30", TimeFormatPreference::H12),
        (Some(2), Some(30), Some(1))
    );
    assert_eq!(
        time_picker_selected_indices("00:05", TimeFormatPreference::H12),
        (Some(0), Some(5), Some(0))
    );
    assert_eq!(
        time_picker_selected_indices("", TimeFormatPreference::H12),
        (None, None, None)
    );
}
