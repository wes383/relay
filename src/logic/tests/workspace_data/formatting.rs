use super::helpers::{make_task, task_with, ts};
use crate::logic::date_format::DateFieldOrder;
use crate::logic::i18n::Locale;
use crate::logic::time_format::TimeFormatPreference;
use crate::logic::workspace_data::{
    format_completed_long, format_completed_short, format_created_long, format_created_short,
    format_due_long, format_due_short,
};

const YMD: DateFieldOrder = DateFieldOrder::Ymd;
const ZH24: (Locale, DateFieldOrder, TimeFormatPreference) =
    (Locale::Zh, YMD, TimeFormatPreference::H24);

// describe("到期时间文案")
// web test: "formatDueShort"
#[test]
fn format_due_short_cases() {
    let today = "2026-12-22";
    let due = |value: &str| task_with(|task| task.due_date = Some(value.to_string()));
    let fmt =
        |task: &crate::logic::workspace_data::Task| format_due_short(task, today, Locale::Zh, YMD);

    assert_eq!(fmt(&make_task()), "未安排");
    assert_eq!(fmt(&due("2026-12-21")), "已逾期");
    assert_eq!(fmt(&due("2026-12-22")), "今天");
    assert_eq!(fmt(&due("2026-12-23")), "明天");
    assert_eq!(fmt(&due("2026-12-24")), "12月24日");
    assert_eq!(fmt(&due("2027-01-02")), "2027年1月2日");
    assert_eq!(
        fmt(&task_with(|task| {
            task.due_date = Some("2026-12-21".to_string());
            task.done = true;
        })),
        "昨天"
    );
    assert_eq!(
        fmt(&task_with(|task| {
            task.due_date = Some("2026-12-20".to_string());
            task.done = true;
        })),
        "12月20日"
    );
}

// web test: "formatDueLong"
#[test]
fn format_due_long_cases() {
    let today = "2026-12-22";
    let due = |value: &str| task_with(|task| task.due_date = Some(value.to_string()));

    assert_eq!(
        format_due_long(&make_task(), today, Locale::Zh, YMD),
        "未安排"
    );
    assert_eq!(
        format_due_long(&due("2026-12-21"), today, Locale::Zh, YMD),
        "已逾期 · 12月21日"
    );
    assert_eq!(
        format_due_long(&due("2026-12-21"), "2027-01-05", Locale::Zh, YMD),
        "已逾期 · 2026年12月21日"
    );
    assert_eq!(
        format_due_long(&due("2026-12-22"), today, Locale::Zh, YMD),
        "今天"
    );
    assert_eq!(
        format_due_long(&due("2026-12-23"), today, Locale::Zh, YMD),
        "明天"
    );
    assert_eq!(
        format_due_long(
            &task_with(|task| {
                task.due_date = Some("2026-12-21".to_string());
                task.done = true;
            }),
            today,
            Locale::Zh,
            YMD
        ),
        "昨天"
    );
}

// describe("完成 / 创建时间文案")
// web test: "空完成时间显示占位符"
#[test]
fn empty_completed_at_shows_placeholder() {
    let today = "2026-12-22";
    let (locale, order, time_format) = ZH24;
    assert_eq!(
        format_completed_short(None, today, locale, order, time_format),
        "—"
    );
    assert_eq!(
        format_completed_long(None, today, locale, order, time_format),
        "—"
    );
}

// web test: "今天、昨天与更早日期"
#[test]
fn completed_times_use_today_yesterday_and_older_dates() {
    let today = "2026-12-22";
    let (locale, order, time_format) = ZH24;
    let short =
        |timestamp: i64| format_completed_short(Some(timestamp), today, locale, order, time_format);
    let long =
        |timestamp: i64| format_completed_long(Some(timestamp), today, locale, order, time_format);

    assert_eq!(short(ts(2026, 12, 22, 9, 5)), "今天 09:05");
    assert_eq!(long(ts(2026, 12, 22, 9, 5)), "今天 09:05");
    assert_eq!(short(ts(2026, 12, 21, 20, 30)), "昨天 20:30");
    assert_eq!(long(ts(2026, 12, 21, 20, 30)), "昨天 20:30");
    assert_eq!(short(ts(2026, 12, 20, 8, 0)), "12月20日");
    assert_eq!(long(ts(2026, 12, 20, 8, 0)), "12月20日 08:00");
    assert_eq!(short(ts(2025, 12, 31, 18, 0)), "2025年12月31日");
}

// web test: "创建时间复用相同规则"
#[test]
fn created_times_reuse_the_same_rules() {
    let today = "2026-12-22";
    let (locale, order, time_format) = ZH24;

    assert_eq!(
        format_created_short(ts(2026, 12, 22, 7, 30), today, locale, order, time_format),
        "今天 07:30"
    );
    assert_eq!(
        format_created_long(ts(2026, 12, 21, 7, 30), today, locale, order, time_format),
        "昨天 07:30"
    );
    assert_eq!(
        format_created_short(ts(2026, 12, 10, 7, 30), today, locale, order, time_format),
        "12月10日"
    );
    assert_eq!(
        format_created_long(ts(2026, 12, 10, 7, 30), today, locale, order, time_format),
        "12月10日 07:30"
    );
}
