//! Recurrence field handlers for the task dialog.

use super::RelayApp;
use crate::logic::date_key::{add_days, parse_date_key};
use crate::logic::date_picker::month_or_today;
use crate::logic::recurrence::{
    RecurrenceFreq, RecurrencePresetId, RecurrenceStopMode, get_weekday_of_date_key,
    recurrence_freq_for_preset, toggle_weekday_selection,
};

impl RelayApp {
    fn task_dialog_default_weekday(&self) -> u8 {
        let base = self
            .task_dialog
            .as_ref()
            .map(|dialog| dialog.due_date.trim())
            .filter(|value| !value.is_empty())
            .unwrap_or(self.today.as_str());
        get_weekday_of_date_key(base).unwrap_or(1)
    }

    pub(in crate::app) fn choose_task_dialog_repeat_preset(&mut self, preset: RecurrencePresetId) {
        let today = self.today.clone();
        let default_weekday = self.task_dialog_default_weekday();
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        dialog.open_dropdown = None;
        dialog.error = None;
        let previous = dialog.recurrence.preset;
        let was_weekly = dialog.recurrence.is_weekly();
        if preset == RecurrencePresetId::Custom {
            if let Some(freq) = recurrence_freq_for_preset(previous) {
                dialog.recurrence.custom_freq = freq;
                if freq == RecurrenceFreq::Weekly && !was_weekly {
                    dialog.recurrence.weekdays = vec![default_weekday];
                    dialog.weekdays_touched = false;
                }
            }
            dialog.recurrence.preset = preset;
        } else {
            dialog.recurrence.preset = preset;
            if preset == RecurrencePresetId::Weekly && !was_weekly {
                dialog.recurrence.weekdays = vec![default_weekday];
                dialog.weekdays_touched = false;
            }
        }
        if preset != RecurrencePresetId::None && dialog.due_date.trim().is_empty() {
            dialog.due_date = today;
            dialog.due_time.clear();
        }
    }

    pub(in crate::app) fn choose_task_dialog_repeat_freq(&mut self, freq: RecurrenceFreq) {
        let default_weekday = self.task_dialog_default_weekday();
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        let was_weekly = dialog.recurrence.is_weekly();
        if freq == RecurrenceFreq::Weekly && !was_weekly {
            dialog.recurrence.weekdays = vec![default_weekday];
            dialog.weekdays_touched = false;
        }
        dialog.recurrence.custom_freq = freq;
        dialog.error = None;
    }

    pub(in crate::app) fn toggle_task_dialog_weekday(&mut self, weekday: u8) {
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        if let Ok(next) = toggle_weekday_selection(&dialog.recurrence.weekdays, weekday) {
            dialog.recurrence.weekdays = next;
            dialog.weekdays_touched = true;
            dialog.error = None;
        }
    }

    pub(in crate::app) fn choose_task_dialog_repeat_stop(&mut self, mode: RecurrenceStopMode) {
        let today = self.today.clone();
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        let base = if dialog.due_date.trim().is_empty() {
            today
        } else {
            dialog.due_date.trim().to_string()
        };
        if mode == RecurrenceStopMode::Date && dialog.recurrence.end_date.trim().is_empty() {
            dialog.recurrence.end_date = add_days(&base, 30);
        }
        if mode == RecurrenceStopMode::Count && dialog.recurrence.max_occurrences.trim().is_empty()
        {
            dialog.recurrence.max_occurrences = "5".to_string();
        }
        dialog.recurrence.stop_mode = mode;
        dialog.error = None;
    }

    pub(in crate::app) fn set_task_dialog_repeat_interval(&mut self, value: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.recurrence.custom_interval = value;
            dialog.error = None;
        }
    }

    pub(in crate::app) fn set_task_dialog_repeat_end_date(&mut self, value: String) {
        let today = self.today.clone();
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.recurrence.end_date = value;
            dialog.open_dropdown = None;
            dialog.error = None;
            if parse_date_key(dialog.recurrence.end_date.trim()).is_some() {
                dialog.repeat_end_picker_month =
                    month_or_today(&dialog.recurrence.end_date, &today);
            }
        }
    }

    pub(in crate::app) fn set_task_dialog_repeat_count(&mut self, value: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.recurrence.max_occurrences = value;
            dialog.error = None;
        }
    }
}
