//! Recurrence input clamping and preset conversions.

use crate::logic::recurrence::schedule::normalize_rule;
use crate::logic::recurrence::{
    MAX_RECURRENCE_INTERVAL, MAX_RECURRENCE_OCCURRENCES, RecurrenceError, RecurrenceFreq,
    RecurrencePresetId, RecurrenceRule, normalize_weekdays,
};

use super::is_workday_rule;

fn clamp_number(value: Option<f64>, fallback: u32, max: u32) -> u32 {
    let Some(value) = value.filter(|value| value.is_finite()) else {
        return fallback;
    };
    let floored = value.floor();
    if floored < 1.0 {
        1
    } else if floored > max as f64 {
        max
    } else {
        floored as u32
    }
}

fn parse_numeric_string(value: Option<&str>) -> Option<f64> {
    let text = value?.trim();
    if text.is_empty() {
        return None;
    }
    text.parse::<f64>().ok()
}

pub fn clamp_recurrence_interval(value: Option<&str>, fallback: u32) -> u32 {
    match value {
        Some(text) if text.trim().is_empty() => fallback,
        None => fallback,
        Some(_) => clamp_number(
            parse_numeric_string(value),
            fallback,
            MAX_RECURRENCE_INTERVAL,
        ),
    }
}

pub fn clamp_recurrence_occurrences(value: Option<&str>, fallback: u32) -> u32 {
    match value {
        Some(text) if text.trim().is_empty() => fallback,
        None => fallback,
        Some(_) => clamp_number(
            parse_numeric_string(value),
            fallback,
            MAX_RECURRENCE_OCCURRENCES,
        ),
    }
}

fn clamp_interval(value: Option<f64>, fallback: u32) -> u32 {
    clamp_number(value, fallback, MAX_RECURRENCE_INTERVAL)
}

pub fn recurrence_freq_for_preset(preset: RecurrencePresetId) -> Option<RecurrenceFreq> {
    match preset {
        RecurrencePresetId::Daily => Some(RecurrenceFreq::Daily),
        RecurrencePresetId::Workdays | RecurrencePresetId::Weekly => Some(RecurrenceFreq::Weekly),
        RecurrencePresetId::Monthly => Some(RecurrenceFreq::Monthly),
        RecurrencePresetId::Yearly => Some(RecurrenceFreq::Yearly),
        RecurrencePresetId::None | RecurrencePresetId::Custom => None,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomRecurrence {
    pub freq: Option<RecurrenceFreq>,
    pub interval: Option<f64>,
    pub weekdays: Option<Vec<u8>>,
}

pub fn rule_for_preset(
    preset: RecurrencePresetId,
    custom: Option<&CustomRecurrence>,
) -> Result<Option<RecurrenceRule>, RecurrenceError> {
    let rule = match preset {
        RecurrencePresetId::None => return Ok(None),
        RecurrencePresetId::Daily => RecurrenceRule::simple(RecurrenceFreq::Daily, 1),
        RecurrencePresetId::Workdays => RecurrenceRule {
            weekdays: Some(vec![1, 2, 3, 4, 5]),
            ..RecurrenceRule::simple(RecurrenceFreq::Weekly, 1)
        },
        RecurrencePresetId::Weekly => {
            let weekdays = match custom.and_then(|value| value.weekdays.as_ref()) {
                Some(values) => normalize_weekdays(values)?,
                None => Vec::new(),
            };
            let mut rule = RecurrenceRule::simple(RecurrenceFreq::Weekly, 1);
            if !weekdays.is_empty() {
                rule.weekdays = Some(weekdays);
            }
            rule
        }
        RecurrencePresetId::Monthly => RecurrenceRule::simple(RecurrenceFreq::Monthly, 1),
        RecurrencePresetId::Yearly => RecurrenceRule::simple(RecurrenceFreq::Yearly, 1),
        RecurrencePresetId::Custom => {
            let freq = custom
                .and_then(|value| value.freq)
                .unwrap_or(RecurrenceFreq::Daily);
            let interval = clamp_interval(custom.and_then(|value| value.interval), 2);
            let mut rule = RecurrenceRule::simple(freq, interval);
            if freq == RecurrenceFreq::Weekly
                && let Some(values) = custom.and_then(|value| value.weekdays.as_ref())
            {
                let weekdays = normalize_weekdays(values)?;
                if !weekdays.is_empty() {
                    rule.weekdays = Some(weekdays);
                }
            }
            rule
        }
    };
    Ok(Some(rule))
}

pub fn preset_for_rule(rule: Option<&RecurrenceRule>) -> RecurrencePresetId {
    let Some(rule) = rule else {
        return RecurrencePresetId::None;
    };
    let normalized = normalize_rule(rule).expect("valid recurrence rule");

    match normalized.freq {
        RecurrenceFreq::Daily => {
            if normalized.interval == 1 {
                RecurrencePresetId::Daily
            } else {
                RecurrencePresetId::Custom
            }
        }
        RecurrenceFreq::Monthly => {
            if normalized.interval == 1 {
                RecurrencePresetId::Monthly
            } else {
                RecurrencePresetId::Custom
            }
        }
        RecurrenceFreq::Yearly => {
            if normalized.interval == 1 {
                RecurrencePresetId::Yearly
            } else {
                RecurrencePresetId::Custom
            }
        }
        RecurrenceFreq::Weekly => {
            let has_weekdays = normalized
                .weekdays
                .as_ref()
                .is_some_and(|weekdays| !weekdays.is_empty());
            if has_weekdays {
                if is_workday_rule(Some(&normalized)) {
                    RecurrencePresetId::Workdays
                } else if normalized.interval == 1 {
                    RecurrencePresetId::Weekly
                } else {
                    RecurrencePresetId::Custom
                }
            } else if normalized.interval == 1 {
                RecurrencePresetId::Weekly
            } else {
                RecurrencePresetId::Custom
            }
        }
    }
}
