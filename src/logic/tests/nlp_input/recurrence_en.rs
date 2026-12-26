//! English recurrence phrases and stop conditions.

use super::common::*;
mod stop;
use crate::logic::recurrence::RecurrenceFreq;

fn assert_recurrence(
    input: &str,
    expected_title: &str,
    date: &str,
    expected_rule: &RecurrenceRule,
) {
    let parsed = p(input);
    assert_eq!(parsed.clean_title, expected_title, "input={input}");
    assert_eq!(parsed.due_date.as_deref(), Some(date), "input={input}");
    assert_eq!(
        parsed.recurrence.as_ref(),
        Some(expected_rule),
        "input={input}"
    );
}

#[test]
fn en_daily_rules() {
    let daily_one = rule(RecurrenceFreq::Daily, 1);
    assert_recurrence("stretch every day", "stretch", "2026-12-25", &daily_one);
    assert_recurrence("stretch daily", "stretch", "2026-12-25", &daily_one);
    assert_recurrence(
        "stretch every 2 days",
        "stretch",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "stretch every two days",
        "stretch",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
    assert_recurrence(
        "stretch every other day",
        "stretch",
        "2026-12-25",
        &rule(RecurrenceFreq::Daily, 2),
    );
}

#[test]
fn en_weekly_rules_and_weekday_lists() {
    let workdays = weekly(1, &[1, 2, 3, 4, 5]);
    assert_recurrence("sync every weekday", "sync", "2026-12-25", &workdays);
    assert_recurrence("sync every weekdays", "sync", "2026-12-25", &workdays);
    assert_recurrence("sync every workday", "sync", "2026-12-25", &workdays);
    assert_recurrence("sync on weekdays", "sync", "2026-12-25", &workdays);
    assert_recurrence("sync monday to friday", "sync", "2026-12-25", &workdays);
    assert_recurrence(
        "sync Monday through Friday",
        "sync",
        "2026-12-25",
        &workdays,
    );
    assert_recurrence("sync mon-fri", "sync", "2026-12-25", &workdays);
    assert_recurrence(
        "sync every monday to friday",
        "sync",
        "2026-12-25",
        &workdays,
    );
    assert_recurrence("sync every week", "sync", "2026-12-25", &weekly(1, &[]));
    assert_recurrence("sync weekly", "sync", "2026-12-25", &weekly(1, &[]));
    assert_recurrence("sync every monday", "sync", "2026-12-28", &weekly(1, &[1]));
    assert_recurrence("sync every Tuesday", "sync", "2026-12-29", &weekly(1, &[2]));
    assert_recurrence("sync every wed", "sync", "2026-12-30", &weekly(1, &[3]));
    assert_recurrence(
        "sync every mon, wed and fri",
        "sync",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence(
        "sync every Monday and Friday",
        "sync",
        "2026-12-25",
        &weekly(1, &[1, 5]),
    );
    assert_recurrence(
        "sync every Monday, Wednesday, and Friday",
        "sync",
        "2026-12-25",
        &weekly(1, &[1, 3, 5]),
    );
    assert_recurrence(
        "sync every other Tuesday",
        "sync",
        "2026-12-29",
        &weekly(2, &[2]),
    );
    assert_recurrence("sync every 2 weeks", "sync", "2026-12-25", &weekly(2, &[]));
    assert_recurrence(
        "sync every two weeks on Monday",
        "sync",
        "2026-12-28",
        &weekly(2, &[1]),
    );
    assert_recurrence(
        "sync every other week",
        "sync",
        "2026-12-25",
        &weekly(2, &[]),
    );
    assert_recurrence(
        "sync every week on Monday",
        "sync",
        "2026-12-28",
        &weekly(1, &[1]),
    );
    assert_recurrence(
        "sync weekly on Monday",
        "sync",
        "2026-12-28",
        &weekly(1, &[1]),
    );
}

#[test]
fn en_monthly_rules() {
    assert_recurrence(
        "pay rent every month",
        "pay rent",
        "2026-12-25",
        &monthly(1, None),
    );
    assert_recurrence(
        "pay rent monthly",
        "pay rent",
        "2026-12-25",
        &monthly(1, None),
    );
    assert_recurrence(
        "pay rent every 2 months",
        "pay rent",
        "2026-12-25",
        &monthly(2, None),
    );
    assert_recurrence(
        "pay rent every other month",
        "pay rent",
        "2026-12-25",
        &monthly(2, None),
    );
    assert_recurrence(
        "pay rent every month on the 1st",
        "pay rent",
        "2027-01-01",
        &monthly(1, Some(1)),
    );
    assert_recurrence(
        "pay rent monthly on the 15th",
        "pay rent",
        "2027-01-15",
        &monthly(1, Some(15)),
    );
    assert_recurrence(
        "pay rent monthly on the last day",
        "pay rent",
        "2026-12-31",
        &monthly(1, Some(31)),
    );
    assert_recurrence(
        "pay rent every month on day 5",
        "pay rent",
        "2027-01-05",
        &monthly(1, Some(5)),
    );
    assert_recurrence(
        "pay rent every month on the 31st",
        "pay rent",
        "2026-12-31",
        &monthly(1, Some(31)),
    );
    assert_recurrence(
        "pay rent on the 1st of every month",
        "pay rent",
        "2027-01-01",
        &monthly(1, Some(1)),
    );
    assert_recurrence(
        "pay rent on the 15th of each month",
        "pay rent",
        "2027-01-15",
        &monthly(1, Some(15)),
    );
    assert_recurrence(
        "pay rent the 3rd of every month",
        "pay rent",
        "2027-01-03",
        &monthly(1, Some(3)),
    );
}

#[test]
fn en_yearly_rules() {
    assert_recurrence("renew every year", "renew", "2026-12-25", &yearly(1, None));
    assert_recurrence("renew yearly", "renew", "2026-12-25", &yearly(1, None));
    assert_recurrence("renew annually", "renew", "2026-12-25", &yearly(1, None));
    assert_recurrence(
        "renew every 2 years",
        "renew",
        "2026-12-25",
        &yearly(2, None),
    );
    assert_recurrence(
        "renew every other year",
        "renew",
        "2026-12-25",
        &yearly(2, None),
    );
    assert_recurrence(
        "renew every year on Dec 31",
        "renew",
        "2026-12-31",
        &yearly(1, Some(31)),
    );
    assert_recurrence(
        "renew yearly on December 31",
        "renew",
        "2026-12-31",
        &yearly(1, Some(31)),
    );
    assert_recurrence(
        "renew every year on Jan 1",
        "renew",
        "2027-01-01",
        &yearly(1, Some(1)),
    );
    assert_recurrence(
        "renew every Dec 31",
        "renew",
        "2026-12-31",
        &yearly(1, Some(31)),
    );
    assert_recurrence(
        "renew every year on 31 Dec",
        "renew",
        "2026-12-31",
        &yearly(1, Some(31)),
    );
}

#[test]
fn en_recurrence_with_times() {
    let parsed = p("standup every day at 8am");
    assert_eq!(parsed.clean_title, "standup");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("08:00"));
    assert_eq!(parsed.recurrence, Some(rule(RecurrenceFreq::Daily, 1)));

    let parsed = p("standup daily at 9am");
    assert_eq!(parsed.clean_title, "standup");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-26"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));

    let parsed = p("standup every Friday 3pm");
    assert_eq!(parsed.clean_title, "standup");
    assert_eq!(parsed.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(parsed.due_time.as_deref(), Some("15:00"));
    assert_eq!(parsed.recurrence, Some(weekly(1, &[5])));

    let parsed = p("standup every Friday 9am");
    assert_eq!(parsed.due_date.as_deref(), Some("2027-01-01"));
    assert_eq!(parsed.due_time.as_deref(), Some("09:00"));
}
