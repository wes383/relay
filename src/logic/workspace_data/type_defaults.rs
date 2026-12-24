//! Non-derivable defaults backing `#[serde(default)]` on workspace payloads.
//!
//! Derivable defaults live on their types via `#[derive(Default)]`; only
//! `RecurrenceRule` needs a custom field value (`interval = 1`). Empty/duplicate
//! IDs and orphan list references are repaired by storage sanitization.

use crate::logic::recurrence::{RecurrenceFreq, RecurrenceRule};

impl Default for RecurrenceRule {
    fn default() -> Self {
        Self {
            freq: RecurrenceFreq::default(),
            interval: 1,
            weekdays: None,
            anchor_day: None,
            end_date: None,
            max_occurrences: None,
        }
    }
}
