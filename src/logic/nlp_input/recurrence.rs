//! Combined recurrence matcher and rule-spec constructors.

use super::scan::valid_interval;
use super::types::RecurrenceSpec;

pub(crate) fn match_at(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let zh = super::recurrence_zh::match_at(chars, pos);
    let en = super::recurrence_en::match_at(chars, pos);
    match (zh, en) {
        (Some(a), Some(b)) => Some(if b.0 > a.0 { b } else { a }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

pub(crate) fn daily(interval: u32) -> Option<RecurrenceSpec> {
    valid_interval(interval).map(|interval| RecurrenceSpec::Daily { interval })
}

pub(crate) fn weekly(interval: u32, days: Vec<u8>) -> Option<RecurrenceSpec> {
    let interval = valid_interval(interval)?;
    let mut weekdays: Vec<u8> = days.into_iter().filter(|day| *day <= 6).collect();
    weekdays.sort_unstable();
    weekdays.dedup();
    Some(RecurrenceSpec::Weekly { interval, weekdays })
}

pub(crate) fn monthly(interval: u32, day: Option<u32>) -> Option<RecurrenceSpec> {
    let interval = valid_interval(interval)?;
    if let Some(day) = day
        && !(1..=31).contains(&day)
    {
        return None;
    }
    Some(RecurrenceSpec::Monthly { interval, day })
}

pub(crate) fn yearly(
    interval: u32,
    month: Option<u32>,
    day: Option<u32>,
) -> Option<RecurrenceSpec> {
    let interval = valid_interval(interval)?;
    match (month, day) {
        (Some(month), Some(day)) => {
            if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
                return None;
            }
            let max_day = super::date_common::days_in_month(2024, month);
            if day > max_day {
                return None;
            }
            Some(RecurrenceSpec::Yearly {
                interval,
                month: Some(month),
                day: Some(day),
            })
        }
        (None, None) => Some(RecurrenceSpec::Yearly {
            interval,
            month: None,
            day: None,
        }),
        _ => None,
    }
}
