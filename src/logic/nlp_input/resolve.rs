//! Turn a raw recurrence spec plus parsed fields into an anchored rule.

use chrono::{Datelike, NaiveDate};

use super::date_common::{add_days, add_months_clamped, clamped_date, first_of_month_after};
use super::types::{Env, RecurrenceSpec};
use crate::logic::date_key::{format_date_key, weekday_sunday_zero};
use crate::logic::recurrence::{
    RecurrenceFreq, RecurrenceRule, normalize_rule, normalize_weekdays,
};

fn time_passed(env: &Env, date: NaiveDate, time: Option<u32>) -> bool {
    date == env.today && time.is_some_and(|t| t < env.now_minutes)
}

/// First occurrence of a spec on or after today (time-aware).
pub(crate) fn anchor_date(
    spec: &RecurrenceSpec,
    env: &Env,
    time: Option<u32>,
) -> Option<NaiveDate> {
    let today = env.today;
    let passed = time_passed(env, today, time);
    match spec {
        RecurrenceSpec::Daily { .. } => add_days(today, if passed { 1 } else { 0 }),
        RecurrenceSpec::Weekly { weekdays, .. } => {
            if weekdays.is_empty() {
                return add_days(today, if passed { 7 } else { 0 });
            }
            let start_offset = if passed { 1 } else { 0 };
            for offset in start_offset..=start_offset + 7 {
                let candidate = add_days(today, offset)?;
                if weekdays.contains(&weekday_sunday_zero(candidate)) {
                    return Some(candidate);
                }
            }
            None
        }
        RecurrenceSpec::Monthly { day, .. } => match day {
            None => {
                if passed {
                    Some(add_months_clamped(today, 1))
                } else {
                    Some(today)
                }
            }
            Some(day) => {
                for months in 0..=120i64 {
                    let first = first_of_month_after(today, months);
                    let candidate = clamped_date(first.year(), first.month(), *day)?;
                    if candidate > today || (candidate == today && !passed) {
                        return Some(candidate);
                    }
                }
                None
            }
        },
        RecurrenceSpec::Yearly { month, day, .. } => match (month, day) {
            (Some(month), Some(day)) => {
                for year in today.year()..=today.year() + 100 {
                    let candidate = clamped_date(year, *month, *day)?;
                    if candidate > today || (candidate == today && !passed) {
                        return Some(candidate);
                    }
                }
                None
            }
            _ => {
                if passed {
                    Some(add_months_clamped(today, 12))
                } else {
                    Some(today)
                }
            }
        },
    }
}

fn build_rule(spec: &RecurrenceSpec) -> Option<RecurrenceRule> {
    let rule = match spec {
        RecurrenceSpec::Daily { interval } => {
            RecurrenceRule::simple(RecurrenceFreq::Daily, *interval)
        }
        RecurrenceSpec::Weekly { interval, weekdays } => {
            let mut rule = RecurrenceRule::simple(RecurrenceFreq::Weekly, *interval);
            if !weekdays.is_empty() {
                rule.weekdays = Some(normalize_weekdays(weekdays).ok()?);
            }
            rule
        }
        RecurrenceSpec::Monthly { interval, day } => {
            let mut rule = RecurrenceRule::simple(RecurrenceFreq::Monthly, *interval);
            if let Some(day) = day {
                rule.anchor_day = Some(u8::try_from(*day).ok()?);
            }
            rule
        }
        RecurrenceSpec::Yearly {
            interval,
            month,
            day,
        } => {
            let mut rule = RecurrenceRule::simple(RecurrenceFreq::Yearly, *interval);
            if month.is_some()
                && let Some(day) = day
            {
                rule.anchor_day = Some(u8::try_from(*day).ok()?);
            }
            rule
        }
    };
    normalize_rule(&rule).ok()
}

/// Resolution output: due date key, rule, and whether a stop date was accepted.
pub(crate) struct ResolvedRecurrence {
    pub due_date: String,
    pub rule: RecurrenceRule,
    pub stop_valid: bool,
}

pub(crate) fn resolve(
    spec: &RecurrenceSpec,
    env: &Env,
    time: Option<u32>,
    explicit_date: Option<NaiveDate>,
    stop_date: Option<NaiveDate>,
    max_occurrences: Option<u32>,
) -> Option<ResolvedRecurrence> {
    let due = explicit_date.or_else(|| anchor_date(spec, env, time))?;
    let mut rule = build_rule(spec)?;
    let mut stop_valid = false;
    if let Some(end) = stop_date
        && end >= due
    {
        rule.end_date = Some(format_date_key(end));
        stop_valid = true;
    }
    if let Some(count) = max_occurrences {
        rule.max_occurrences = Some(count);
    }
    let rule = normalize_rule(&rule).ok()?;
    Some(ResolvedRecurrence {
        due_date: format_date_key(due),
        rule,
        stop_valid,
    })
}
