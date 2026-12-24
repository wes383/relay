//! Anchor and stop-condition helpers for recurrence rules.

use chrono::Datelike;

use crate::logic::recurrence::schedule::{normalize_rule, parse_required};
use crate::logic::recurrence::{
    RecurrenceError, RecurrenceFreq, RecurrenceRule, RecurrenceStopMode,
};

/// Bind monthly/yearly rules to the due day, optionally reusing a previous anchor.
pub fn with_recurrence_anchor(
    rule: Option<&RecurrenceRule>,
    due_date: &str,
    previous_rule: Option<&RecurrenceRule>,
) -> Result<Option<RecurrenceRule>, RecurrenceError> {
    let Some(rule) = rule else {
        return Ok(None);
    };
    let mut normalized = normalize_rule(rule)?;
    if !matches!(
        normalized.freq,
        RecurrenceFreq::Monthly | RecurrenceFreq::Yearly
    ) {
        return Ok(Some(normalized));
    }

    let previous_anchor = match previous_rule {
        Some(previous) if previous.freq == normalized.freq && previous.anchor_day.is_some() => {
            normalize_rule(previous)?.anchor_day
        }
        _ => None,
    };
    let anchor_day = normalized
        .anchor_day
        .or(previous_anchor)
        .unwrap_or(parse_required(due_date)?.day() as u8);
    normalized.anchor_day = Some(anchor_day);
    Ok(Some(normalized))
}

pub fn stop_mode_for_rule(
    rule: Option<&RecurrenceRule>,
) -> Result<RecurrenceStopMode, RecurrenceError> {
    let Some(rule) = rule else {
        return Ok(RecurrenceStopMode::Never);
    };
    let normalized = normalize_rule(rule)?;
    if normalized.end_date.is_some() {
        return Ok(RecurrenceStopMode::Date);
    }
    if normalized.max_occurrences.is_some() {
        return Ok(RecurrenceStopMode::Count);
    }
    Ok(RecurrenceStopMode::Never)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurrenceStopInput {
    pub mode: RecurrenceStopMode,
    pub end_date: Option<String>,
    pub max_occurrences: Option<u32>,
}

/// Replace the stop condition; unselected stop fields are cleared.
pub fn with_recurrence_stop(
    rule: Option<&RecurrenceRule>,
    stop: &RecurrenceStopInput,
) -> Result<Option<RecurrenceRule>, RecurrenceError> {
    let Some(rule) = rule else {
        return Ok(None);
    };
    let normalized = normalize_rule(rule)?;
    let mut next = normalized;
    next.end_date = None;
    next.max_occurrences = None;

    match stop.mode {
        RecurrenceStopMode::Date => {
            let Some(end_date) = stop.end_date.as_deref().filter(|value| !value.is_empty()) else {
                return Err(RecurrenceError::MissingEndDate);
            };
            next.end_date = Some(end_date.to_string());
        }
        RecurrenceStopMode::Count => {
            let Some(max_occurrences) = stop.max_occurrences else {
                return Err(RecurrenceError::MissingOccurrences);
            };
            next.max_occurrences = Some(max_occurrences);
        }
        RecurrenceStopMode::Never => {}
    }

    normalize_rule(&next).map(Some)
}
