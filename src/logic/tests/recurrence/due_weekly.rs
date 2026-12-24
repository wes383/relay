use super::helpers::{daily, weekly, weekly_with_days, workdays};
use crate::logic::recurrence::get_next_due_date;

fn next(rule: &crate::logic::recurrence::RecurrenceRule, due: &str, completed: &str) -> String {
    get_next_due_date(rule, due, completed).unwrap()
}

// describe("getNextDueDate · 每天")
// web test: "当天完成，下一次是明天"
#[test]
fn daily_completed_same_day_is_tomorrow() {
    assert_eq!(next(&daily(1), "2026-12-21", "2026-12-21"), "2026-12-22");
}

// web test: "提前完成，下一次从原截止日往后推"
#[test]
fn daily_completed_early_counts_from_due_date() {
    assert_eq!(next(&daily(1), "2026-12-25", "2026-12-21"), "2026-12-26");
}

// web test: "自定义每 3 天，按原截止日对齐周期"
#[test]
fn daily_every_three_days_aligns_to_due_date() {
    assert_eq!(next(&daily(3), "2026-12-21", "2026-12-21"), "2026-12-24");
    assert_eq!(next(&daily(3), "2026-12-21", "2026-12-22"), "2026-12-24");
    assert_eq!(next(&daily(3), "2026-12-21", "2026-12-24"), "2026-12-27");
}

// web test: "逾期完成时跳过已经错过的周期"
#[test]
fn daily_completed_late_skips_missed_cycles() {
    assert_eq!(next(&daily(3), "2026-12-21", "2026-12-26"), "2026-12-27");
    assert_eq!(next(&daily(10), "2026-01-01", "2026-03-05"), "2026-03-12");
}

// web test: "跨年计算"
#[test]
fn daily_crosses_year() {
    assert_eq!(next(&daily(3), "2026-12-30", "2026-12-30"), "2027-01-02");
}

// web test: "闰年 2 月"
#[test]
fn daily_leap_february() {
    assert_eq!(next(&daily(2), "2028-02-28", "2028-02-28"), "2028-03-01");
    assert_eq!(next(&daily(1), "2027-02-28", "2027-02-28"), "2027-03-01");
}

// describe("getNextDueDate · 工作日")
// web test: "周五完成，下一次是下周一"
#[test]
fn workdays_friday_to_monday() {
    assert_eq!(next(&workdays(), "2026-01-09", "2026-01-09"), "2026-01-12");
}

// web test: "周一完成，下一次是周二"
#[test]
fn workdays_monday_to_tuesday() {
    assert_eq!(next(&workdays(), "2026-01-05", "2026-01-05"), "2026-01-06");
}

// web test: "提前完成，跳过原截止日"
#[test]
fn workdays_completed_early_skips_due_date() {
    assert_eq!(next(&workdays(), "2026-01-09", "2026-01-07"), "2026-01-12");
}

// web test: "周末完成或截止在周末，下一次是周一"
#[test]
fn workdays_weekend_moves_to_monday() {
    assert_eq!(next(&workdays(), "2026-01-10", "2026-01-10"), "2026-01-12");
    assert_eq!(next(&workdays(), "2026-01-11", "2026-01-11"), "2026-01-12");
}

// web test: "逾期完成时跳过已错过的工作日"
#[test]
fn workdays_completed_late_skips_missed_days() {
    assert_eq!(next(&workdays(), "2026-01-09", "2026-01-13"), "2026-01-14");
    assert_eq!(next(&workdays(), "2026-01-09", "2026-01-17"), "2026-01-19");
}

// web test: "跨年工作日"
#[test]
fn workdays_cross_year() {
    assert_eq!(next(&workdays(), "2026-12-31", "2026-12-31"), "2027-01-01");
    assert_eq!(next(&workdays(), "2026-12-31", "2027-01-01"), "2027-01-04");
}

// describe("getNextDueDate · 每周")
// web test: "默认沿用截止日期的星期"
#[test]
fn weekly_defaults_to_due_weekday() {
    assert_eq!(next(&weekly(1), "2026-01-07", "2026-01-07"), "2026-01-14");
}

// web test: "提前完成，仍从原截止日往后推一周"
#[test]
fn weekly_completed_early_pushes_week_from_due() {
    assert_eq!(next(&weekly(1), "2026-01-14", "2026-01-07"), "2026-01-21");
}

// web test: "每 2 周：提前、按时、逾期与跳过非活跃周"
#[test]
fn weekly_every_two_weeks_early_on_time_late_and_inactive() {
    assert_eq!(next(&weekly(2), "2026-01-07", "2026-01-07"), "2026-01-21");
    assert_eq!(next(&weekly(2), "2026-01-07", "2026-01-14"), "2026-01-21");
    assert_eq!(next(&weekly(2), "2026-01-07", "2026-01-21"), "2026-02-04");
}

// web test: "跨年"
#[test]
fn weekly_crosses_year() {
    assert_eq!(next(&weekly(1), "2026-12-30", "2026-12-30"), "2027-01-06");
}

// web test: "指定多个星期：只在选中的星期发生"
#[test]
fn weekly_multiple_weekdays_only_on_selected_days() {
    let rule = weekly_with_days(1, &[1, 3, 5]);
    assert_eq!(next(&rule, "2026-01-07", "2026-01-07"), "2026-01-09");
    assert_eq!(next(&rule, "2026-01-07", "2026-01-09"), "2026-01-12");
    assert_eq!(next(&rule, "2026-01-07", "2026-01-10"), "2026-01-12");
    assert_eq!(next(&rule, "2026-01-05", "2026-01-06"), "2026-01-07");
}

// web test: "每 2 周 + 多个星期，只在活跃周命中"
#[test]
fn weekly_every_two_weeks_with_multiple_days_only_hits_active_weeks() {
    let rule = weekly_with_days(2, &[1, 5]);
    assert_eq!(next(&rule, "2026-01-05", "2026-01-05"), "2026-01-09");
    assert_eq!(next(&rule, "2026-01-05", "2026-01-09"), "2026-01-19");
    assert_eq!(next(&rule, "2026-01-05", "2026-01-10"), "2026-01-19");
    assert_eq!(next(&rule, "2026-01-05", "2026-01-20"), "2026-01-23");
    assert_eq!(next(&rule, "2026-01-05", "2026-01-24"), "2026-02-02");
}

// web test: "weekdays 会去重并忽略顺序；空数组回退到原截止日星期"
#[test]
fn weekly_weekdays_deduplicate_and_empty_falls_back() {
    assert_eq!(
        next(&weekly_with_days(1, &[5, 1, 5]), "2026-01-05", "2026-01-05"),
        "2026-01-09"
    );
    assert_eq!(
        next(&weekly_with_days(1, &[]), "2026-01-07", "2026-01-07"),
        "2026-01-14"
    );
}

// web test: "包含周日与周六的周期"
#[test]
fn weekly_includes_sunday_and_saturday() {
    let rule = weekly_with_days(1, &[0, 6]);
    assert_eq!(next(&rule, "2026-01-11", "2026-01-11"), "2026-01-17");
    assert_eq!(next(&rule, "2026-01-11", "2026-01-17"), "2026-01-18");
}
