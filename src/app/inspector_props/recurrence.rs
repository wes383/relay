use crate::app::RelayApp;
use crate::logic::date_key::{
    add_days, format_date_key, local_timestamp_for_date_key, parse_date_key,
};
use crate::logic::recurrence::{
    CustomRecurrence, RecurrenceFreq, RecurrencePresetId, RecurrenceStopInput, RecurrenceStopMode,
    clamp_recurrence_interval, clamp_recurrence_occurrences, get_weekday_of_date_key,
    recurrence_freq_for_preset, rule_for_preset, toggle_weekday_selection, with_recurrence_stop,
};
use crate::logic::task_mutations::{set_task_completed_at_in_place, set_task_recurrence_in_place};

impl RelayApp {
    pub(in crate::app) fn set_inspector_completed_now(&mut self) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let now = self.now_millis();
        let changed = set_task_completed_at_in_place(&mut self.data, &task_id, now);
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }

    pub(in crate::app) fn save_inspector_completed(&mut self) {
        let Some((date, hour, minute)) = self.inspector.completed_values() else {
            return;
        };
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        if parse_date_key(&date).is_none() {
            return;
        }
        let timestamp = local_timestamp_for_date_key(&date, hour, minute);
        let changed = set_task_completed_at_in_place(&mut self.data, &task_id, timestamp);
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }

    pub(in crate::app) fn recurrence_default_weekday(&self) -> u8 {
        let due_date = self
            .selected_task()
            .and_then(|task| task.due_date.clone())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| self.today.clone());
        get_weekday_of_date_key(&due_date).unwrap_or(1)
    }

    pub(in crate::app) fn choose_recurrence_preset(&mut self, preset: RecurrencePresetId) {
        if preset == RecurrencePresetId::None {
            self.apply_recurrence_rule(None);
            return;
        }
        let default_weekday = self.recurrence_default_weekday();
        let Some(draft) = self.inspector.recurrence.as_mut() else {
            return;
        };
        let previous = draft.preset;
        if preset == RecurrencePresetId::Custom {
            let was_weekly = draft.is_weekly();
            if let Some(freq) = recurrence_freq_for_preset(previous) {
                draft.custom_freq = freq;
                if freq == RecurrenceFreq::Weekly && !was_weekly {
                    draft.weekdays = vec![default_weekday];
                }
            }
            draft.preset = RecurrencePresetId::Custom;
            return;
        }
        let was_weekly = draft.is_weekly();
        draft.preset = preset;
        if preset == RecurrencePresetId::Weekly && !was_weekly {
            draft.weekdays = vec![default_weekday];
        }
    }

    pub(in crate::app) fn choose_recurrence_freq(&mut self, freq: RecurrenceFreq) {
        let default_weekday = self.recurrence_default_weekday();
        let Some(draft) = self.inspector.recurrence.as_mut() else {
            return;
        };
        let was_weekly = draft.is_weekly();
        if freq == RecurrenceFreq::Weekly && !was_weekly {
            draft.weekdays = vec![default_weekday];
        }
        draft.custom_freq = freq;
    }

    pub(in crate::app) fn toggle_recurrence_weekday(&mut self, weekday: u8) {
        let Some(draft) = self.inspector.recurrence.as_mut() else {
            return;
        };
        if let Ok(next) = toggle_weekday_selection(&draft.weekdays, weekday) {
            draft.weekdays = next;
        }
    }

    pub(in crate::app) fn choose_recurrence_stop(&mut self, mode: RecurrenceStopMode) {
        let base_date = self
            .selected_task()
            .and_then(|task| task.due_date.clone())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| self.today.clone());
        let Some(draft) = self.inspector.recurrence.as_mut() else {
            return;
        };
        if mode == RecurrenceStopMode::Date && draft.end_date.trim().is_empty() {
            draft.end_date = add_days(&base_date, 30);
        }
        if mode == RecurrenceStopMode::Count && draft.max_occurrences.trim().is_empty() {
            draft.max_occurrences = "5".to_string();
        }
        draft.stop_mode = mode;
    }

    pub(in crate::app) fn save_recurrence(&mut self) {
        let Some(draft) = self.inspector.recurrence.clone() else {
            return;
        };
        let Some(task) = self.selected_task().cloned() else {
            return;
        };
        let due_date = task.due_date.as_deref();
        if !draft.can_save(due_date) {
            return;
        }
        let custom = CustomRecurrence {
            freq: Some(draft.custom_freq),
            interval: Some(clamp_recurrence_interval(Some(&draft.custom_interval), 2) as f64),
            weekdays: Some(draft.weekdays.clone()),
        };
        let Ok(Some(base_rule)) = rule_for_preset(draft.preset, Some(&custom)) else {
            return;
        };
        let stop = match draft.stop_mode {
            RecurrenceStopMode::Never => RecurrenceStopInput {
                mode: RecurrenceStopMode::Never,
                end_date: None,
                max_occurrences: None,
            },
            RecurrenceStopMode::Date => {
                let Some(end) = parse_date_key(draft.end_date.trim()) else {
                    return;
                };
                RecurrenceStopInput {
                    mode: RecurrenceStopMode::Date,
                    end_date: Some(format_date_key(end)),
                    max_occurrences: None,
                }
            }
            RecurrenceStopMode::Count => RecurrenceStopInput {
                mode: RecurrenceStopMode::Count,
                end_date: None,
                max_occurrences: Some(clamp_recurrence_occurrences(
                    Some(&draft.max_occurrences),
                    5,
                )),
            },
        };
        let Ok(Some(rule)) = with_recurrence_stop(Some(&base_rule), &stop) else {
            return;
        };
        self.apply_recurrence_rule(Some(rule));
    }

    pub(in crate::app) fn apply_recurrence_rule(
        &mut self,
        rule: Option<crate::logic::recurrence::RecurrenceRule>,
    ) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let changed = set_task_recurrence_in_place(&mut self.data, &task_id, rule, &self.today);
        if self.apply_inspector_change(changed) {
            self.inspector.popover = None;
        }
    }
}
