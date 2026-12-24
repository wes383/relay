use super::helpers::{
    daily, monthly, monthly_anchored, weekly, weekly_with_days, workdays, yearly, yearly_anchored,
};
use crate::logic::recurrence::{RecurrenceRule, describe_recurrence, get_next_due_date};
use crate::logic::tests::recurrence::helpers::ZH;

// describe("输入校验与边界")
// web test: "无效日期会抛出 RangeError"
#[test]
fn invalid_dates_return_errors() {
    assert!(get_next_due_date(&daily(1), "2026-02-30", "2026-02-28").is_err());
    assert!(get_next_due_date(&daily(1), "2026-13-01", "2026-12-01").is_err());
    assert!(get_next_due_date(&daily(1), "2026-1-1", "2026-01-01").is_err());
    assert!(get_next_due_date(&daily(1), "2026-01-01", "not-a-date").is_err());
}

fn bad_rule(freq: crate::logic::recurrence::RecurrenceFreq, interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(freq, interval)
}

// web test: "无效规则会抛出 RangeError"
#[test]
fn invalid_rules_return_errors() {
    use crate::logic::recurrence::RecurrenceFreq;

    // Original also checks: unknown freq, interval -2 / 1.5 / NaN, weekdays [-1] / [1.5] / "1,2",
    // anchorDay 1.5. Rust's enums and integer/vector types reject those at compile time.
    let mut bad_rules = vec![
        bad_rule(RecurrenceFreq::Daily, 0),
        bad_rule(RecurrenceFreq::Daily, 1000),
    ];
    let mut bad_weekdays = weekly(1);
    bad_weekdays.weekdays = Some(vec![7]);
    bad_rules.push(bad_weekdays);
    let mut bad_anchor_zero = monthly(1);
    bad_anchor_zero.anchor_day = Some(0);
    bad_rules.push(bad_anchor_zero);
    let mut bad_anchor_32 = monthly(1);
    bad_anchor_32.anchor_day = Some(32);
    bad_rules.push(bad_anchor_32);
    let mut bad_yearly_anchor = yearly(1);
    bad_yearly_anchor.anchor_day = Some(0);
    bad_rules.push(bad_yearly_anchor);

    for bad_rule in bad_rules {
        assert!(get_next_due_date(&bad_rule, "2026-01-01", "2026-01-01").is_err());
    }
}

// web test: "计算结果永远严格晚于原截止日和完成日"
#[test]
fn next_due_date_is_strictly_later_than_due_and_completion() {
    let rules = vec![
        daily(3),
        workdays(),
        weekly(1),
        weekly_with_days(2, &[1, 3, 5]),
        monthly(1),
        monthly(3),
        yearly(1),
        yearly(2),
    ];
    let due_dates = ["2024-02-29", "2025-12-31", "2026-01-31", "2026-06-30"];
    let completed_dates = [
        "2024-01-01",
        "2024-02-28",
        "2025-12-31",
        "2026-01-01",
        "2026-03-01",
        "2027-12-31",
    ];

    for rule in &rules {
        for due in due_dates {
            for completed in completed_dates {
                let next = get_next_due_date(rule, due, completed).unwrap();
                let base = if completed > due { completed } else { due };
                assert!(
                    next.as_str() > base,
                    "{} {} / {} => {}",
                    describe_recurrence(Some(rule), ZH, None),
                    due,
                    completed,
                    next
                );
            }
        }
    }
    let _ = (monthly_anchored(1, 1), yearly_anchored(1, 1));
}
