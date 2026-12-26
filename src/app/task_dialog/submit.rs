//! Validation and submit pipeline for the task create/edit dialog.

use crate::app::animation::OverlayKind;
use crate::app::{InspectorState, RelayApp};
use crate::logic::date_key::{format_date_key, parse_date_key};
use crate::logic::recurrence::{
    CustomRecurrence, RecurrenceRule, RecurrenceStopInput, RecurrenceStopMode,
    clamp_recurrence_interval, clamp_recurrence_occurrences, rule_for_preset,
    with_recurrence_anchor, with_recurrence_stop,
};
use crate::logic::task_mutations::{create_task_in_place, edit_task_in_place};
use crate::logic::time_format::normalize_time_input;
use crate::logic::workspace_data::{NavId, TabId, TaskDraft, new_id};
use crate::strings::messages;

use super::TaskDialogMode;

impl RelayApp {
    fn set_task_dialog_error(&mut self, error: &'static str) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.error = Some(error);
            dialog.open_dropdown = None;
        }
    }

    pub(in crate::app) fn submit_task_dialog(&mut self) {
        if self.animations.overlay_closing(OverlayKind::TaskDialog) {
            return;
        }
        let Some(dialog) = self.task_dialog.as_ref() else {
            return;
        };
        let m = messages(self.settings.locale);
        let title = dialog.title.trim().to_owned();
        if title.is_empty() {
            self.set_task_dialog_error(m.dialogs.title_required_error);
            return;
        }

        let mode = dialog.mode;
        let task_id = dialog.task_id.clone();
        let description = dialog.description.text().trim().to_owned();
        let priority = dialog.priority;
        let initial_due_date = dialog.initial_due_date.clone();
        let due_input = dialog.due_date.trim().to_owned();
        let time_input = dialog.due_time.trim().to_owned();
        let recurrence_draft = dialog.recurrence.clone();
        let list_id = if dialog.list_id.is_empty() {
            self.data
                .lists
                .first()
                .map(|list| list.id.clone())
                .unwrap_or_default()
        } else {
            dialog.list_id.clone()
        };

        let due_date = if due_input.is_empty() {
            None
        } else {
            match parse_date_key(&due_input) {
                Some(date) => Some(format_date_key(date)),
                None => {
                    self.set_task_dialog_error(m.dialogs.invalid_due_error);
                    return;
                }
            }
        };

        let custom = CustomRecurrence {
            freq: Some(recurrence_draft.custom_freq),
            interval: Some(
                clamp_recurrence_interval(Some(&recurrence_draft.custom_interval), 2) as f64,
            ),
            weekdays: Some(recurrence_draft.weekdays.clone()),
        };
        let raw_rule = match rule_for_preset(recurrence_draft.preset, Some(&custom)) {
            Ok(rule) => rule,
            Err(_) => {
                self.set_task_dialog_error(m.dialogs.check_repeat_stop_error);
                return;
            }
        };
        let resolved_due_date = due_date.or_else(|| raw_rule.as_ref().map(|_| self.today.clone()));

        let due_time = if resolved_due_date.is_some() && !time_input.is_empty() {
            match normalize_time_input(&time_input) {
                Some(time) => Some(time),
                None => {
                    self.set_task_dialog_error(m.dialogs.invalid_due_error);
                    return;
                }
            }
        } else {
            None
        };

        let recurrence = match raw_rule {
            None => None,
            Some(base_rule) => {
                let stop = match recurrence_draft.stop_mode {
                    RecurrenceStopMode::Never => RecurrenceStopInput {
                        mode: RecurrenceStopMode::Never,
                        end_date: None,
                        max_occurrences: None,
                    },
                    RecurrenceStopMode::Date => {
                        let end_text = recurrence_draft.end_date.trim();
                        if end_text.is_empty() {
                            self.set_task_dialog_error(m.dialogs.select_end_date_error);
                            return;
                        }
                        let Some(end) = parse_date_key(end_text) else {
                            self.set_task_dialog_error(m.dialogs.check_repeat_stop_error);
                            return;
                        };
                        let end_key = format_date_key(end);
                        if let Some(due) = resolved_due_date.as_deref()
                            && end_key.as_str() < due
                        {
                            self.set_task_dialog_error(m.dialogs.end_date_before_due_error);
                            return;
                        }
                        RecurrenceStopInput {
                            mode: RecurrenceStopMode::Date,
                            end_date: Some(end_key),
                            max_occurrences: None,
                        }
                    }
                    RecurrenceStopMode::Count => RecurrenceStopInput {
                        mode: RecurrenceStopMode::Count,
                        end_date: None,
                        max_occurrences: Some(clamp_recurrence_occurrences(
                            Some(&recurrence_draft.max_occurrences),
                            5,
                        )),
                    },
                };
                let with_stop = match with_recurrence_stop(Some(&base_rule), &stop) {
                    Ok(rule) => rule,
                    Err(_) => {
                        self.set_task_dialog_error(m.dialogs.check_repeat_stop_error);
                        return;
                    }
                };
                let due_changed = resolved_due_date.as_deref().unwrap_or("") != initial_due_date;
                let existing_rule: Option<RecurrenceRule> = if mode == TaskDialogMode::Edit {
                    task_id.as_deref().and_then(|id| {
                        self.data
                            .tasks
                            .iter()
                            .find(|task| task.id == id)
                            .and_then(|task| task.recurrence.clone())
                    })
                } else {
                    None
                };
                let previous_rule = if due_changed {
                    None
                } else {
                    existing_rule.as_ref()
                };
                let anchor_date = resolved_due_date.as_deref().unwrap_or(&self.today);
                match with_recurrence_anchor(with_stop.as_ref(), anchor_date, previous_rule) {
                    Ok(rule) => rule,
                    Err(_) => {
                        self.set_task_dialog_error(m.dialogs.check_repeat_stop_error);
                        return;
                    }
                }
            }
        };

        let reminder_lead_minutes = if due_time.is_some() {
            match self.task_dialog_reminder_value() {
                Ok(value) => value,
                Err(error) => {
                    self.set_task_dialog_error(error);
                    return;
                }
            }
        } else {
            None
        };
        let draft = TaskDraft {
            title,
            description,
            list_id,
            due_date: resolved_due_date,
            due_time,
            reminder_lead_minutes,
            priority,
            recurrence,
        };
        self.apply_task_dialog_draft(mode, task_id.as_deref(), draft);
    }

    fn apply_task_dialog_draft(
        &mut self,
        mode: TaskDialogMode,
        task_id: Option<&str>,
        draft: TaskDraft,
    ) {
        match mode {
            TaskDialogMode::Create => {
                let now = self.now_millis();
                let task = create_task_in_place(&mut self.data, new_id("task"), draft, now);
                if self.active_list_id.is_none() && self.active_nav == NavId::Completed {
                    self.active_nav = NavId::MyTasks;
                }
                self.active_tab = TabId::All;
                self.record_navigation();
                self.inspector_closing = false;
                self.selected_task_id = Some(task.id);
                self.task_sheet_open = !crate::logic::layout::inspector_docked(self.tier());
                self.inspector = InspectorState::default();
                self.mark_dirty();
            }
            TaskDialogMode::Edit => {
                let Some(target_id) = task_id else {
                    self.close_task_dialog();
                    return;
                };
                if edit_task_in_place(&mut self.data, target_id, draft) {
                    self.mark_dirty();
                }
            }
        }
        self.close_task_dialog();
    }
}
