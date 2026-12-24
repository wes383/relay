use crate::logic::i18n::Locale;
use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};

pub fn daily(interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(RecurrenceFreq::Daily, interval)
}

pub fn weekly(interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(RecurrenceFreq::Weekly, interval)
}

pub fn weekly_with_days(interval: u32, weekdays: &[u8]) -> RecurrenceRule {
    let mut rule = weekly(interval);
    rule.weekdays = Some(weekdays.to_vec());
    rule
}

pub fn monthly(interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(RecurrenceFreq::Monthly, interval)
}

pub fn monthly_anchored(anchor_day: u8, interval: u32) -> RecurrenceRule {
    let mut rule = monthly(interval);
    rule.anchor_day = Some(anchor_day);
    rule
}

pub fn yearly(interval: u32) -> RecurrenceRule {
    RecurrenceRule::simple(RecurrenceFreq::Yearly, interval)
}

pub fn yearly_anchored(anchor_day: u8, interval: u32) -> RecurrenceRule {
    let mut rule = yearly(interval);
    rule.anchor_day = Some(anchor_day);
    rule
}

pub fn workdays() -> RecurrenceRule {
    weekly_with_days(1, &[1, 2, 3, 4, 5])
}

pub fn with_end_date(mut rule: RecurrenceRule, end_date: &str) -> RecurrenceRule {
    rule.end_date = Some(end_date.to_string());
    rule
}

pub fn with_max_occurrences(mut rule: RecurrenceRule, max_occurrences: u32) -> RecurrenceRule {
    rule.max_occurrences = Some(max_occurrences);
    rule
}

pub const ZH: Locale = Locale::Zh;
pub const EN: Locale = Locale::En;
