//! Inspector UI state and recurrence draft defaults.

use iced::widget::text_editor;

use crate::logic::date_key::{format_date_key, parse_date_key};
use crate::logic::recurrence::{
    RecurrenceFreq, RecurrencePresetId, RecurrenceRule, RecurrenceStopMode,
    get_weekday_of_date_key, normalize_weekdays, preset_for_rule, recurrence_freq_for_preset,
    stop_mode_for_rule,
};
use crate::logic::time_format::normalize_time_input;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorPopover {
    List,
    Priority,
    Due,
    Reminder,
    Repeat,
    CompletedAt,
}

#[derive(Debug, Clone)]
pub struct RecurrenceDraft {
    pub preset: RecurrencePresetId,
    pub custom_freq: RecurrenceFreq,
    pub custom_interval: String,
    pub weekdays: Vec<u8>,
    pub stop_mode: RecurrenceStopMode,
    pub end_date: String,
    pub max_occurrences: String,
}

impl RecurrenceDraft {
    pub fn new(rule: Option<&RecurrenceRule>, due_date: Option<&str>, today: &str) -> Self {
        let preset = preset_for_rule(rule);
        let base_date = due_date.filter(|value| !value.is_empty()).unwrap_or(today);
        let default_weekday = get_weekday_of_date_key(base_date).unwrap_or(1);
        let custom_freq = match preset {
            RecurrencePresetId::Custom => {
                rule.map(|item| item.freq).unwrap_or(RecurrenceFreq::Daily)
            }
            _ => recurrence_freq_for_preset(preset).unwrap_or(RecurrenceFreq::Daily),
        };
        let custom_interval = if preset == RecurrencePresetId::Custom {
            rule.map(|item| item.interval.to_string())
                .unwrap_or_else(|| "2".to_string())
        } else {
            "2".to_string()
        };
        let weekdays = match rule {
            Some(item)
                if item.freq == RecurrenceFreq::Weekly
                    && item.weekdays.as_ref().is_some_and(|days| !days.is_empty()) =>
            {
                normalize_weekdays(item.weekdays.as_deref().unwrap_or(&[]))
                    .unwrap_or_else(|_| vec![default_weekday])
            }
            _ => vec![default_weekday],
        };
        let stop_mode = stop_mode_for_rule(rule).unwrap_or(RecurrenceStopMode::Never);
        let end_date = rule
            .and_then(|item| item.end_date.clone())
            .unwrap_or_default();
        let max_occurrences = rule
            .and_then(|item| item.max_occurrences)
            .map(|count| count.to_string())
            .unwrap_or_else(|| "5".to_string());
        Self {
            preset,
            custom_freq,
            custom_interval,
            weekdays,
            stop_mode,
            end_date,
            max_occurrences,
        }
    }

    pub fn is_weekly(&self) -> bool {
        self.preset == RecurrencePresetId::Weekly
            || (self.preset == RecurrencePresetId::Custom
                && self.custom_freq == RecurrenceFreq::Weekly)
    }

    pub fn is_custom(&self) -> bool {
        self.preset == RecurrencePresetId::Custom
    }

    pub fn end_date_invalid(&self, due_date: Option<&str>) -> bool {
        if self.stop_mode != RecurrenceStopMode::Date {
            return false;
        }
        let trimmed = self.end_date.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Some(end) = parse_date_key(trimmed) else {
            return true;
        };
        let end_key = format_date_key(end);
        due_date
            .filter(|value| !value.is_empty())
            .is_some_and(|due| end_key.as_str() < due)
    }

    pub fn can_save(&self, due_date: Option<&str>) -> bool {
        if self.stop_mode == RecurrenceStopMode::Date && self.end_date.trim().is_empty() {
            return false;
        }
        !self.end_date_invalid(due_date)
    }
}

#[derive(Default)]
pub struct InspectorState {
    pub menu_open: bool,
    pub popover: Option<InspectorPopover>,
    pub title_draft: Option<String>,
    pub description_draft: Option<text_editor::Content>,
    pub subtask_adding: bool,
    pub subtask_title: String,
    pub due_date_input: String,
    pub due_time_input: String,
    pub due_month: String,
    pub due_time_picker_open: bool,
    pub reminder_custom_input: String,
    pub recurrence: Option<RecurrenceDraft>,
    pub recurrence_end_month: String,
    pub recurrence_end_picker_open: bool,
    pub completed_date_input: String,
    pub completed_time_input: String,
    pub completed_month: String,
    pub completed_time_picker_open: bool,
}

impl InspectorState {
    pub fn due_values(&self) -> Option<(String, Option<String>)> {
        let date = parse_date_key(self.due_date_input.trim())?;
        let time_text = self.due_time_input.trim();
        let time = if time_text.is_empty() {
            None
        } else {
            Some(normalize_time_input(time_text)?)
        };
        Some((format_date_key(date), time))
    }

    pub fn completed_values(&self) -> Option<(String, u32, u32)> {
        let date = parse_date_key(self.completed_date_input.trim())?;
        let time = normalize_time_input(&self.completed_time_input)?;
        let (hour, minute) = time.split_once(':')?;
        Some((
            format_date_key(date),
            hour.parse().ok()?,
            minute.parse().ok()?,
        ))
    }
}
