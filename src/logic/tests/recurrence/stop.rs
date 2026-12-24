use super::helpers::{
    daily, monthly, monthly_anchored, with_end_date, with_max_occurrences, workdays,
};
use crate::logic::recurrence::{
    NextRecurrenceOccurrence, RecurrenceError, RecurrenceRule, RecurrenceStopInput,
    RecurrenceStopMode, clamp_recurrence_occurrences, describe_recurrence, get_next_occurrence,
    stop_mode_for_rule, with_recurrence_anchor, with_recurrence_stop,
};
use crate::logic::tests::recurrence::helpers::ZH;

fn next_occurrence(
    rule: &RecurrenceRule,
    due: &str,
    completed: &str,
    current: u32,
) -> Option<NextRecurrenceOccurrence> {
    get_next_occurrence(rule, due, completed, current).unwrap()
}

// describe("循环停止条件")
// web test: "结束日期：下一次日期超过结束日期后停止，当天仍允许"
#[test]
fn end_date_stops_after_limit_but_allows_same_day() {
    let rule = with_end_date(daily(1), "2026-12-22");
    assert_eq!(
        next_occurrence(&rule, "2026-12-21", "2026-12-21", 1),
        Some(NextRecurrenceOccurrence {
            due_date: "2026-12-22".to_string(),
            occurrence_index: 2,
        })
    );
    assert_eq!(next_occurrence(&rule, "2026-12-22", "2026-12-22", 2), None);
}

// web test: "次数：达到总次数后不再生成下一次"
#[test]
fn count_stops_after_total_occurrences() {
    let rule = with_max_occurrences(daily(1), 2);
    assert_eq!(
        next_occurrence(&rule, "2026-12-21", "2026-12-21", 1),
        Some(NextRecurrenceOccurrence {
            due_date: "2026-12-22".to_string(),
            occurrence_index: 2,
        })
    );
    assert_eq!(next_occurrence(&rule, "2026-12-22", "2026-12-22", 2), None);
    assert_eq!(
        next_occurrence(
            &with_max_occurrences(daily(1), 1),
            "2026-12-21",
            "2026-12-21",
            1
        ),
        None
    );
}

// web test: "同时存在日期和次数限制时，任一条件先满足即停止"
#[test]
fn either_date_or_count_stop_ends_recurrence() {
    let mut rule = with_end_date(daily(1), "2026-12-22");
    rule.max_occurrences = Some(5);
    assert_eq!(next_occurrence(&rule, "2026-12-22", "2026-12-22", 2), None);

    let mut rule = with_end_date(daily(1), "2026-12-31");
    rule.max_occurrences = Some(2);
    assert_eq!(next_occurrence(&rule, "2026-12-21", "2026-12-21", 2), None);
}

// web test: "停止条件作用于周/月规则并保留原有计算逻辑"
#[test]
fn stop_conditions_apply_to_weekly_and_monthly_rules() {
    let rule = with_end_date(workdays(), "2026-01-06");
    assert_eq!(
        next_occurrence(&rule, "2026-01-05", "2026-01-05", 1),
        Some(NextRecurrenceOccurrence {
            due_date: "2026-01-06".to_string(),
            occurrence_index: 2,
        })
    );
    assert_eq!(next_occurrence(&rule, "2026-01-06", "2026-01-06", 2), None);

    let monthly_rule = with_max_occurrences(monthly_anchored(31, 1), 3);
    assert_eq!(
        next_occurrence(&monthly_rule, "2026-01-31", "2026-01-31", 3),
        None
    );
}

// web test: "非法停止条件会抛出校验错误"
#[test]
fn invalid_stop_conditions_are_rejected() {
    assert!(
        get_next_occurrence(
            &with_end_date(daily(1), "2026-02-30"),
            "2026-01-01",
            "2026-01-01",
            1
        )
        .is_err()
    );
    assert!(
        get_next_occurrence(
            &with_end_date(daily(1), "2026-1-1"),
            "2026-01-01",
            "2026-01-01",
            1
        )
        .is_err()
    );
    assert!(
        get_next_occurrence(
            &with_max_occurrences(daily(1), 0),
            "2026-01-01",
            "2026-01-01",
            1
        )
        .is_err()
    );
    assert!(
        get_next_occurrence(
            &with_max_occurrences(daily(1), 1000),
            "2026-01-01",
            "2026-01-01",
            1
        )
        .is_err()
    );
    // Original also checks fractional 1.5; `max_occurrences: u32` rejects it at compile time.
}

fn stop_input(
    mode: RecurrenceStopMode,
    end_date: Option<&str>,
    max_occurrences: Option<u32>,
) -> RecurrenceStopInput {
    RecurrenceStopInput {
        mode,
        end_date: end_date.map(str::to_string),
        max_occurrences,
    }
}

// web test: "withRecurrenceStop 替换并清理停止字段"
#[test]
fn with_stop_replaces_and_clears_stop_fields() {
    let base = with_recurrence_anchor(Some(&monthly(1)), "2026-01-31", None)
        .unwrap()
        .unwrap();
    let dated = with_recurrence_stop(
        Some(&base),
        &stop_input(RecurrenceStopMode::Date, Some("2026-06-30"), None),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        dated,
        RecurrenceRule {
            freq: monthly(1).freq,
            interval: 1,
            weekdays: None,
            anchor_day: Some(31),
            end_date: Some("2026-06-30".to_string()),
            max_occurrences: None,
        }
    );

    let counted = with_recurrence_stop(
        Some(&dated),
        &stop_input(RecurrenceStopMode::Count, None, Some(4)),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        counted,
        RecurrenceRule {
            freq: monthly(1).freq,
            interval: 1,
            weekdays: None,
            anchor_day: Some(31),
            end_date: None,
            max_occurrences: Some(4),
        }
    );

    let never = with_recurrence_stop(
        Some(&counted),
        &stop_input(RecurrenceStopMode::Never, None, None),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        never,
        RecurrenceRule {
            freq: monthly(1).freq,
            interval: 1,
            weekdays: None,
            anchor_day: Some(31),
            end_date: None,
            max_occurrences: None,
        }
    );
    assert_eq!(
        with_recurrence_stop(None, &stop_input(RecurrenceStopMode::Count, None, Some(3))).unwrap(),
        None
    );
    assert_eq!(
        with_recurrence_stop(
            Some(&base),
            &stop_input(RecurrenceStopMode::Date, Some(""), None)
        ),
        Err(RecurrenceError::MissingEndDate)
    );
    assert_eq!(
        with_recurrence_stop(
            Some(&base),
            &stop_input(RecurrenceStopMode::Count, None, Some(0))
        ),
        Err(RecurrenceError::InvalidOccurrences)
    );
}

// web test: "stopModeForRule、描述与次数输入辅助"
#[test]
fn stop_mode_description_and_occurrence_clamp_helpers() {
    assert_eq!(stop_mode_for_rule(None).unwrap(), RecurrenceStopMode::Never);
    assert_eq!(
        stop_mode_for_rule(Some(&daily(1))).unwrap(),
        RecurrenceStopMode::Never
    );
    assert_eq!(
        stop_mode_for_rule(Some(&with_end_date(daily(1), "2026-12-31"))).unwrap(),
        RecurrenceStopMode::Date
    );
    assert_eq!(
        stop_mode_for_rule(Some(&with_max_occurrences(daily(1), 3))).unwrap(),
        RecurrenceStopMode::Count
    );

    assert_eq!(
        describe_recurrence(Some(&with_end_date(daily(1), "2026-12-31")), ZH, None),
        "每天 · 至 2026-12-31"
    );
    assert_eq!(
        describe_recurrence(Some(&with_max_occurrences(workdays(), 5)), ZH, None),
        "工作日 · 共 5 次"
    );
    assert_eq!(
        describe_recurrence(
            Some(&with_max_occurrences(
                super::helpers::weekly_with_days(2, &[1, 5]),
                6
            )),
            ZH,
            None
        ),
        "每 2 周的周一、周五 · 共 6 次"
    );

    assert_eq!(clamp_recurrence_occurrences(Some(""), 5), 5);
    assert_eq!(clamp_recurrence_occurrences(Some("abc"), 5), 5);
    assert_eq!(clamp_recurrence_occurrences(Some("0"), 5), 1);
    assert_eq!(clamp_recurrence_occurrences(Some("2.9"), 5), 2);
    assert_eq!(clamp_recurrence_occurrences(Some("1000"), 5), 999);
    assert_eq!(clamp_recurrence_occurrences(Some(""), 3), 3);
}
