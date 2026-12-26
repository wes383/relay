//! English date phrases: relative words, weekdays, month names, durations.

use super::common::*;
use crate::logic::week_start::WeekStart;

#[test]
fn en_relative_day_words_and_day_parts() {
    assert_date("call mom today", "call mom", "2026-12-25");
    assert_date("call mom tonight", "call mom", "2026-12-25");
    assert_date("call mom tomorrow", "call mom", "2026-12-26");
    assert_date("call mom tomorrow morning", "call mom", "2026-12-26");
    assert_date("call mom this evening", "call mom", "2026-12-25");
    assert_date_time("call mom tomorrow noon", "call mom", "2026-12-26", "12:00");
    assert_date_time(
        "call mom tomorrow at 3pm",
        "call mom",
        "2026-12-26",
        "15:00",
    );
    assert_date_time("call mom tonight at 8", "call mom", "2026-12-25", "20:00");
    assert_date_time(
        "call mom tomorrow afternoon at 3",
        "call mom",
        "2026-12-26",
        "15:00",
    );
}

#[test]
fn en_bare_and_qualified_weekdays() {
    assert_date("standup friday", "standup", "2026-12-25");
    assert_date("standup monday", "standup", "2026-12-28");
    assert_date("standup tuesday", "standup", "2026-12-29");
    assert_date("standup wednesday", "standup", "2026-12-30");
    assert_date("standup thursday", "standup", "2026-12-31");
    assert_date("standup saturday", "standup", "2026-12-26");
    assert_date("standup sunday", "standup", "2026-12-27");
    assert_date("standup mon", "standup", "2026-12-28");
    assert_date("standup tue", "standup", "2026-12-29");
    assert_date("standup tues", "standup", "2026-12-29");
    assert_date("standup thu", "standup", "2026-12-31");
    assert_date("standup thur", "standup", "2026-12-31");
    assert_date("standup thurs", "standup", "2026-12-31");
    assert_date("standup fri", "standup", "2026-12-25");
    assert_date("standup Wed", "standup", "2026-12-30");
    assert_date("standup on Sat", "standup", "2026-12-26");
    assert_date("standup on Sun", "standup", "2026-12-27");
    assert_date("standup this friday", "standup", "2026-12-25");
    assert_date("standup next friday", "standup", "2027-01-01");
    assert_date("standup next monday", "standup", "2026-12-28");
    assert_date("standup this sunday", "standup", "2026-12-27");
    assert_date("standup next sunday", "standup", "2027-01-03");
}

#[test]
fn en_weekend_and_next_units() {
    assert_date("laundry weekend", "laundry", "2026-12-27");
    assert_date("laundry this weekend", "laundry", "2026-12-27");
    assert_date("laundry next weekend", "laundry", "2027-01-03");
    assert_date("laundry next week", "laundry", "2026-12-28");
    assert_date("laundry next month", "laundry", "2027-01-01");
    assert_date("laundry next year", "laundry", "2027-01-01");
    assert_date("laundry end of month", "laundry", "2026-12-31");
    assert_date("laundry end of the month", "laundry", "2026-12-31");
    let r = p_at("laundry weekend", TODAY, NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-26"));
    let r = p_at("laundry next week", TODAY, NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2026-12-27"));
    let r = p_at("laundry next weekend", TODAY, NOW, WeekStart::Sunday);
    assert_eq!(r.due_date.as_deref(), Some("2027-01-02"));
}

#[test]
fn en_relative_durations() {
    assert_date("submit report in 3 days", "submit report", "2026-12-28");
    assert_date("submit report in two weeks", "submit report", "2027-01-08");
    assert_date("submit report in 1 month", "submit report", "2027-01-25");
    assert_date("submit report in 2 months", "submit report", "2027-02-25");
    assert_date("submit report in a week", "submit report", "2027-01-01");
    assert_date(
        "submit report 3 days from now",
        "submit report",
        "2026-12-28",
    );
    assert_date(
        "submit report 2 weeks from today",
        "submit report",
        "2027-01-08",
    );
    assert_date("submit report 5 days later", "submit report", "2026-12-30");
    assert_date(
        "submit report in 3 days from now",
        "submit report",
        "2026-12-28",
    );
}

#[test]
fn en_absolute_dates() {
    assert_date("party Dec 31", "party", "2026-12-31");
    assert_date("party December 31st", "party", "2026-12-31");
    assert_date("party Dec. 31, 2027", "party", "2027-12-31");
    assert_date("party Dec 31 2027", "party", "2027-12-31");
    assert_date("party 31 Dec", "party", "2026-12-31");
    assert_date("party 31st December 2027", "party", "2027-12-31");
    assert_date("party Jan 5", "party", "2027-01-05");
    assert_date("party May 5", "party", "2027-05-05");
    assert_date("party Feb 29", "party", "2028-02-29");
    assert_date("party March 15", "party", "2027-03-15");
    assert_date("party 2027-01-05", "party", "2027-01-05");
    assert_date("party 2027/01/05", "party", "2027-01-05");
    assert_date("party 1/5/2027", "party", "2027-01-05");
    assert_date("party 1/5", "party", "2027-01-05");
    assert_date("party 12/31", "party", "2026-12-31");
}

#[test]
fn en_prepositions_are_consumed() {
    assert_date("submit report on Friday", "submit report", "2026-12-25");
    assert_date("submit report by Friday", "submit report", "2026-12-25");
    assert_date("submit report due Friday", "submit report", "2026-12-25");
    assert_date("submit report before Friday", "submit report", "2026-12-25");
    assert_date("submit report from Friday", "submit report", "2026-12-25");
    assert_date(
        "submit report starting Friday",
        "submit report",
        "2026-12-25",
    );
    assert_date("submit report due on Friday", "submit report", "2026-12-25");
    assert_date(
        "submit report starting on Friday",
        "submit report",
        "2026-12-25",
    );
    let r = p("prepare slides for meeting on Friday at 3pm");
    assert_eq!(r.clean_title, "prepare slides for meeting");
    assert_eq!(r.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(r.due_time.as_deref(), Some("15:00"));
    let r = p("submit report on Friday 3pm");
    assert_eq!(r.clean_title, "submit report");
    assert_eq!(r.due_date.as_deref(), Some("2026-12-25"));
    assert_eq!(r.due_time.as_deref(), Some("15:00"));
}

#[test]
fn en_false_positives_and_invalid_dates() {
    assert_title("may call mom", "may call mom");
    assert_title("sat down and rest", "sat down and rest");
    assert_title("put on sun cream", "put on sun cream");
    assert_title("they wed him", "they wed him");
    assert_title("watch the sunset", "watch the sunset");
    assert_title("party Feb 30", "party Feb 30");
    assert_title("party 13/40", "party 13/40");
    assert_title("party 2026-02-30", "party 2026-02-30");
    assert_title("party 5月32日", "party 5月32日");
    assert_title("the march of time", "the march of time");
    assert_date("maybe tomorrow", "maybe", "2026-12-26");
}
