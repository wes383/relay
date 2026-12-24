use super::helpers::{monthly, monthly_anchored, yearly, yearly_anchored};
use crate::logic::recurrence::get_next_due_date;

fn next(rule: &crate::logic::recurrence::RecurrenceRule, due: &str, completed: &str) -> String {
    get_next_due_date(rule, due, completed).unwrap()
}

// describe("getNextDueDate · 每月")
// web test: "31 号在小月取月末"
#[test]
fn monthly_day_31_clamps_to_month_end() {
    assert_eq!(next(&monthly(1), "2026-01-31", "2026-01-31"), "2026-02-28");
    assert_eq!(next(&monthly(1), "2024-01-31", "2024-01-31"), "2024-02-29");
}

// web test: "小月月末完成后仍按原来的 31 号锚点计算"
#[test]
fn monthly_month_end_keeps_original_anchor() {
    let rule = monthly_anchored(31, 1);
    assert_eq!(next(&rule, "2026-02-28", "2026-02-28"), "2026-03-31");
    assert_eq!(next(&rule, "2024-02-29", "2024-02-29"), "2024-03-31");
}

// web test: "30 号在小月取月末，之后回到 30 号"
#[test]
fn monthly_day_30_returns_to_30_after_short_month() {
    assert_eq!(next(&monthly(1), "2026-01-30", "2026-01-30"), "2026-02-28");
    assert_eq!(
        next(&monthly_anchored(30, 1), "2026-02-28", "2026-02-28"),
        "2026-03-30"
    );
}

// web test: "提前完成不会重复原截止日"
#[test]
fn monthly_completed_early_does_not_repeat_due_date() {
    assert_eq!(next(&monthly(1), "2026-03-31", "2026-03-01"), "2026-04-30");
}

// web test: "逾期完成时跳过错过的月份"
#[test]
fn monthly_completed_late_skips_missed_months() {
    let rule = monthly_anchored(31, 1);
    assert_eq!(next(&rule, "2026-01-31", "2026-02-27"), "2026-02-28");
    assert_eq!(next(&rule, "2026-02-28", "2026-02-28"), "2026-03-31");
    assert_eq!(next(&rule, "2026-02-28", "2026-03-01"), "2026-03-31");
    assert_eq!(next(&rule, "2026-03-31", "2026-04-30"), "2026-05-31");
}

// web test: "自定义每 3 个月"
#[test]
fn monthly_every_three_months() {
    let rule = monthly_anchored(31, 3);
    assert_eq!(next(&rule, "2026-01-31", "2026-01-31"), "2026-04-30");
    assert_eq!(next(&rule, "2026-04-29", "2026-04-29"), "2026-04-30");
    assert_eq!(next(&rule, "2026-04-30", "2026-04-29"), "2026-07-31");
    assert_eq!(next(&rule, "2026-04-30", "2026-04-30"), "2026-07-31");
}

// web test: "跨年月份计算"
#[test]
fn monthly_crosses_year() {
    assert_eq!(next(&monthly(1), "2026-11-30", "2026-11-30"), "2026-12-30");
    assert_eq!(next(&monthly(1), "2026-12-31", "2026-12-31"), "2027-01-31");
    assert_eq!(next(&monthly(2), "2026-12-31", "2026-12-31"), "2027-02-28");
}

// describe("getNextDueDate · 每年")
// web test: "普通年份"
#[test]
fn yearly_regular_year() {
    assert_eq!(next(&yearly(1), "2026-06-15", "2026-06-15"), "2027-06-15");
}

// web test: "2 月 29 日在平年取 2 月 28 日，闰年回到 29 日"
#[test]
fn yearly_feb_29_clamps_in_regular_year_and_returns_in_leap_year() {
    let rule = yearly_anchored(29, 1);
    assert_eq!(next(&rule, "2024-02-29", "2024-02-29"), "2025-02-28");
    assert_eq!(next(&rule, "2025-02-28", "2025-02-27"), "2026-02-28");
    assert_eq!(next(&rule, "2025-02-28", "2025-02-28"), "2026-02-28");
    assert_eq!(next(&rule, "2028-02-28", "2028-02-28"), "2028-02-29");
}

// web test: "提前完成从原截止日算"
#[test]
fn yearly_completed_early_counts_from_due_date() {
    assert_eq!(next(&yearly(1), "2027-06-15", "2026-12-01"), "2028-06-15");
}

// web test: "自定义每 2 年"
#[test]
fn yearly_every_two_years() {
    let rule = yearly_anchored(29, 2);
    assert_eq!(next(&rule, "2024-02-29", "2024-02-29"), "2026-02-28");
    assert_eq!(next(&rule, "2026-02-28", "2026-02-28"), "2028-02-29");
    assert_eq!(next(&yearly(2), "2024-06-15", "2028-06-15"), "2030-06-15");
}

// web test: "逾期完成跳过错过的年份"
#[test]
fn yearly_completed_late_skips_missed_years() {
    assert_eq!(next(&yearly(1), "2024-06-15", "2027-07-01"), "2028-06-15");
}
