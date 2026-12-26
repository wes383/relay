//! Mixed Chinese/English phrases combining tokens, dates, times, and recurrence.

use super::common::*;
use crate::logic::recurrence::RecurrenceFreq;
use crate::logic::workspace_data::TaskPriority;

#[test]
fn chinese_full_combination() {
    let parsed = p("#工作 p1 明天下午3点 写周报");
    assert_eq!(parsed.clean_title, "写周报");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert!(parsed.has_recognition());
}

#[test]
fn english_full_combination() {
    let parsed = p("#Deep Work p1 meeting tomorrow at 3pm");
    assert_eq!(parsed.clean_title, "meeting");
    assert_eq!(parsed.list_id.as_deref(), Some("deep"));
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
}

#[test]
fn compact_tokens_without_spaces() {
    let parsed = p("#工作p1明天开会");
    assert_eq!(parsed.clean_title, "开会");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
}

#[test]
fn full_recurrence_with_count_and_stop() {
    let parsed = p("#Deep Work p1 每周一三五 早上7点 晨跑 共20次 到2027-03-31");
    assert_eq!(parsed.clean_title, "晨跑");
    assert_eq!(parsed.list_id.as_deref(), Some("deep"));
    assert_eq!(parsed.priority, Some(TaskPriority::P1));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-28"));
    assert_eq!(parsed.due_time.as_deref(), Some("07:00"));
    let mut expected = weekly(1, &[1, 3, 5]);
    expected.end_date = Some("2027-03-31".into());
    expected.max_occurrences = Some(20);
    assert_eq!(parsed.recurrence, Some(expected));
}

#[test]
fn daily_with_time_and_count() {
    let parsed = p("每天 早上8点 跑步 总计30次");
    assert_eq!(parsed.clean_title, "跑步");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("08:00"));
    let mut expected = rule(RecurrenceFreq::Daily, 1);
    expected.max_occurrences = Some(30);
    assert_eq!(parsed.recurrence, Some(expected));
}

#[test]
fn weekly_with_end_date() {
    let parsed = p("每周三下午2点 开周会 直到2027-01-31");
    assert_eq!(parsed.clean_title, "开周会");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-30"));
    assert_eq!(parsed.due_time.as_deref(), Some("14:00"));
    let mut expected = weekly(1, &[3]);
    expected.end_date = Some("2027-01-31".into());
    assert_eq!(parsed.recurrence, Some(expected));
}

#[test]
fn english_monthly_on_day_with_time() {
    let parsed = p("pay rent every month on the 1st at 9am #工作");
    assert_eq!(parsed.clean_title, "pay rent");
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
    assert_eq!(parsed.recurrence, Some(monthly(1, Some(1))));
}

#[test]
fn english_weekly_with_time_and_list() {
    let parsed = p("team sync every Friday 10:00 #Study");
    assert_eq!(parsed.clean_title, "team sync");
    assert_eq!(parsed.list_id.as_deref(), Some("study"));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("10:00"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[5])));
}

#[test]
fn chinese_weekly_time_passed_rolls_to_next_week() {
    let parsed = p("每周五 9:00 团队同步");
    assert_eq!(parsed.clean_title, "团队同步");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[5])));
}

#[test]
fn day_period_ranges_and_suffixes() {
    assert_date_time("明天下午3点到5点开会", "开会", "2026-12-26", "15:00");
    assert_date_time("周五 3点到5点 开会", "开会", "2026-12-25", "03:00");
    let parsed = p("p3 #工作 今天 下午 3:30 前 交材料");
    assert_eq!(parsed.clean_title, "交材料");
    assert_eq!(parsed.priority, Some(TaskPriority::P3));
    assert_eq!(parsed.list_id.as_deref(), Some("work"));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:30"));
}

#[test]
fn english_time_ranges_and_by_prefix() {
    assert_date_time(
        "tomorrow 9am-11am standup",
        "standup",
        "2026-12-26",
        "09:00",
    );
    assert_date_time("call mom tonight 8pm", "call mom", "2026-12-25", "20:00");
    assert_date_time(
        "#工作 buy milk tomorrow 8am",
        "buy milk",
        "2026-12-26",
        "08:00",
    );
    let parsed = p("每天 by 9am standup");
    assert_eq!(parsed.clean_title, "standup");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));
}

#[test]
fn relative_durations_mixed_languages() {
    let parsed = p("review PR 2 hours from now");
    assert_eq!(parsed.clean_title, "review PR");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("12:00"));

    let parsed = p("in 30 minutes standup");
    assert_eq!(parsed.clean_title, "standup");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("10:30"));

    let parsed = p("半小时后 热牛奶");
    assert_eq!(parsed.clean_title, "热牛奶");
    assert_eq!(parsed.due_time.as_deref(), Some("10:30"));

    let parsed = p("2天后 交房租");
    assert_eq!(parsed.clean_title, "交房租");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-27"));
    assert_eq!(parsed.due_time, None);
}

#[test]
fn absolute_dates_in_mixed_phrases() {
    let parsed = p("1月5日 下午2点 年度复盘 p2 #工作");
    assert_eq!(parsed.clean_title, "年度复盘");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-05"));
    assert_eq!(parsed.due_time.as_deref(), Some("14:00"));
    assert_eq!(parsed.priority, Some(TaskPriority::P2));
    assert_eq!(parsed.list_id.as_deref(), Some("work"));

    assert_date_time(
        "Dec 31 11:59pm submit report",
        "submit report",
        "2026-12-31",
        "23:59",
    );
    assert_date_time(
        "next Monday 9am dentist #Study",
        "dentist",
        "2026-12-28",
        "09:00",
    );
    let parsed = p("买牛奶 明早8点");
    assert_eq!(parsed.clean_title, "买牛奶");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("08:00"));
}

#[test]
fn mixed_english_chinese_tokens_and_recurrence() {
    let parsed = p("p2 #Study 每周一 晚上8点 复习");
    assert_eq!(parsed.clean_title, "复习");
    assert_eq!(parsed.priority, Some(TaskPriority::P2));
    assert_eq!(parsed.list_id.as_deref(), Some("study"));
    assert_eq!(parsed.due_time.as_deref(), Some("20:00"));
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-28"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[1])));
}
