//! English recurrence stop conditions and negative cases.

use super::super::common::*;
use super::assert_recurrence;
use crate::logic::recurrence::RecurrenceFreq;
#[test]
fn en_stop_conditions() {
    for input in [
        "stretch every day for 5 times",
        "stretch every day 5 times total",
        "stretch every day for 5 occurrences",
    ] {
        let parsed = p(input);
        let mut expected = rule(RecurrenceFreq::Daily, 1);
        expected.max_occurrences = Some(5);
        assert_eq!(parsed.clean_title, "stretch", "input={input}");
        assert_eq!(parsed.recurrence, Some(expected), "input={input}");
    }
    let parsed = p("stretch every Monday for 3 times");
    let mut expected = weekly(1, &[1]);
    expected.max_occurrences = Some(3);
    assert_eq!(parsed.clean_title, "stretch");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-28"));
    assert_eq!(parsed.recurrence, Some(expected));

    for input in [
        "stretch every day until Dec 31",
        "stretch every day till Dec 31",
        "stretch every day ending Dec 31",
        "stride every day through Friday",
    ] {
        let parsed = p(input);
        let mut expected = rule(RecurrenceFreq::Daily, 1);
        if input.starts_with("stretch") {
            expected.end_date = Some("2026-12-31".into());
            assert_eq!(parsed.clean_title, "stretch", "input={input}");
        } else {
            expected.end_date = Some("2026-12-25".into());
            assert_eq!(parsed.clean_title, "stride", "input={input}");
        }
        assert_eq!(parsed.recurrence, Some(expected), "input={input}");
    }
}

#[test]
fn en_invalid_stop_and_negative_cases() {
    let parsed = p("stretch every day until 2026-12-20");
    assert_eq!(parsed.clean_title, "stretch until 2026-12-20");
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));

    assert_title("every thing is fine", "every thing is fine");
    assert_title("everybody knows", "everybody knows");
    assert_recurrence(
        "buy some every day",
        "buy some",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 1),
    );
    assert_title("new day new start", "new day new start");
}
