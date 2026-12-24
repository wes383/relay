//! Rule validation and next-occurrence calculations.

use chrono::{Datelike, Duration, NaiveDate};

use crate::logic::date_key::{format_date_key, parse_date_key, weekday_sunday_zero};
use crate::logic::recurrence::{
    MAX_RECURRENCE_INTERVAL, MAX_RECURRENCE_OCCURRENCES, RecurrenceError, RecurrenceFreq,
    RecurrenceRule, normalize_weekdays,
};

const MONTH_DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    if month == 2 && is_leap_year(year) {
        29
    } else {
        MONTH_DAYS[(month - 1) as usize]
    }
}

pub(crate) fn parse_required(date_key: &str) -> Result<NaiveDate, RecurrenceError> {
    parse_date_key(date_key).ok_or(RecurrenceError::InvalidDate)
}

fn add_days(date: NaiveDate, days: i64) -> Result<NaiveDate, RecurrenceError> {
    date.checked_add_signed(Duration::days(days))
        .ok_or(RecurrenceError::UnableToCompute)
}

/// Validate and canonicalize a rule (drops weekdays/anchorDay for irrelevant freqs).
pub fn normalize_rule(rule: &RecurrenceRule) -> Result<RecurrenceRule, RecurrenceError> {
    if !(1..=MAX_RECURRENCE_INTERVAL).contains(&rule.interval) {
        return Err(RecurrenceError::InvalidInterval);
    }

    let mut normalized = RecurrenceRule::simple(rule.freq, rule.interval);

    if rule.freq == RecurrenceFreq::Weekly
        && let Some(weekdays) = &rule.weekdays
    {
        let unique = normalize_weekdays(weekdays)?;
        if !unique.is_empty() {
            normalized.weekdays = Some(unique);
        }
    }

    if matches!(rule.freq, RecurrenceFreq::Monthly | RecurrenceFreq::Yearly)
        && let Some(anchor_day) = rule.anchor_day
    {
        if !(1..=31).contains(&anchor_day) {
            return Err(RecurrenceError::InvalidAnchorDay);
        }
        normalized.anchor_day = Some(anchor_day);
    }

    if let Some(end_date) = &rule.end_date {
        parse_required(end_date).map_err(|_| RecurrenceError::InvalidEndDate)?;
        normalized.end_date = Some(end_date.clone());
    }

    if let Some(max_occurrences) = rule.max_occurrences {
        if !(1..=MAX_RECURRENCE_OCCURRENCES).contains(&max_occurrences) {
            return Err(RecurrenceError::InvalidOccurrences);
        }
        normalized.max_occurrences = Some(max_occurrences);
    }

    Ok(normalized)
}

fn weekday_of(date: NaiveDate) -> u8 {
    weekday_sunday_zero(date)
}

fn start_of_week_monday(date: NaiveDate) -> NaiveDate {
    let offset = (weekday_of(date) + 6) % 7;
    date - Duration::days(offset as i64)
}

fn next_daily(
    rule: &RecurrenceRule,
    due: NaiveDate,
    base: NaiveDate,
) -> Result<String, RecurrenceError> {
    let elapsed = base.signed_duration_since(due).num_days();
    let cycles = elapsed.div_euclid(rule.interval as i64) + 1;
    let next = add_days(due, cycles * rule.interval as i64)?;
    Ok(format_date_key(next))
}

fn next_weekly(
    rule: &RecurrenceRule,
    due: NaiveDate,
    base: NaiveDate,
) -> Result<String, RecurrenceError> {
    let selected = rule
        .weekdays
        .clone()
        .unwrap_or_else(|| vec![weekday_of(due)]);
    let anchor_week_start = start_of_week_monday(due);
    let mut week_start = start_of_week_monday(add_days(base, 1)?);
    let week_offset = week_start
        .signed_duration_since(anchor_week_start)
        .num_days()
        / 7;
    let remainder = week_offset.rem_euclid(rule.interval as i64);

    if remainder != 0 {
        week_start = add_days(week_start, (rule.interval as i64 - remainder) * 7)?;
    }

    for pass in 0..2 {
        let candidate_start = add_days(base, 1)?;
        let start_offset = if pass == 0 && candidate_start > week_start {
            candidate_start.signed_duration_since(week_start).num_days()
        } else {
            0
        };
        let normalized_start = start_offset.clamp(0, 6);
        for offset in normalized_start..7 {
            let candidate = add_days(week_start, offset)?;
            if selected.contains(&weekday_of(candidate)) {
                return Ok(format_date_key(candidate));
            }
        }
        week_start = add_days(week_start, rule.interval as i64 * 7)?;
    }

    Err(RecurrenceError::UnableToCompute)
}

fn next_monthly(
    rule: &RecurrenceRule,
    due: NaiveDate,
    base: NaiveDate,
) -> Result<String, RecurrenceError> {
    let anchor_day = rule.anchor_day.unwrap_or(due.day() as u8) as u32;
    let anchor_index = due.year() * 12 + (due.month() as i32 - 1);
    let base_index = base.year() * 12 + (base.month() as i32 - 1);
    let mut cycle = ((base_index - anchor_index) / rule.interval as i32).max(0);

    loop {
        let month_index = anchor_index + cycle * rule.interval as i32;
        let year = month_index.div_euclid(12);
        let month = (month_index - year * 12 + 1) as u32;
        let day = anchor_day.min(days_in_month(year, month));
        let candidate =
            NaiveDate::from_ymd_opt(year, month, day).ok_or(RecurrenceError::UnableToCompute)?;
        if candidate > base {
            return Ok(format_date_key(candidate));
        }
        cycle += 1;
    }
}

fn next_yearly(
    rule: &RecurrenceRule,
    due: NaiveDate,
    base: NaiveDate,
) -> Result<String, RecurrenceError> {
    let anchor_day = rule.anchor_day.unwrap_or(due.day() as u8) as u32;
    let mut cycle = ((base.year() - due.year()) / rule.interval as i32).max(0);

    loop {
        let year = due.year() + cycle * rule.interval as i32;
        let day = anchor_day.min(days_in_month(year, due.month()));
        let candidate = NaiveDate::from_ymd_opt(year, due.month(), day)
            .ok_or(RecurrenceError::UnableToCompute)?;
        if candidate > base {
            return Ok(format_date_key(candidate));
        }
        cycle += 1;
    }
}

/// Next due date strictly later than both `due_date` and `completed_on`.
pub fn get_next_due_date(
    rule: &RecurrenceRule,
    due_date: &str,
    completed_on: &str,
) -> Result<String, RecurrenceError> {
    let due = parse_required(due_date)?;
    let completed = parse_required(completed_on)?;
    let normalized = normalize_rule(rule)?;
    let base = if completed > due { completed } else { due };

    match normalized.freq {
        RecurrenceFreq::Daily => next_daily(&normalized, due, base),
        RecurrenceFreq::Weekly => next_weekly(&normalized, due, base),
        RecurrenceFreq::Monthly => next_monthly(&normalized, due, base),
        RecurrenceFreq::Yearly => next_yearly(&normalized, due, base),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextRecurrenceOccurrence {
    pub due_date: String,
    pub occurrence_index: u32,
}

/// Compute the next occurrence and apply stop conditions.
pub fn get_next_occurrence(
    rule: &RecurrenceRule,
    due_date: &str,
    completed_on: &str,
    current_occurrence: u32,
) -> Result<Option<NextRecurrenceOccurrence>, RecurrenceError> {
    let normalized = normalize_rule(rule)?;
    let current = if current_occurrence > 0 {
        current_occurrence
    } else {
        1
    };
    let next_occurrence_index = current + 1;

    if let Some(max_occurrences) = normalized.max_occurrences
        && next_occurrence_index > max_occurrences
    {
        return Ok(None);
    }

    let next_due_date = get_next_due_date(&normalized, due_date, completed_on)?;
    if let Some(end_date) = &normalized.end_date
        && &next_due_date > end_date
    {
        return Ok(None);
    }

    Ok(Some(NextRecurrenceOccurrence {
        due_date: next_due_date,
        occurrence_index: next_occurrence_index,
    }))
}
