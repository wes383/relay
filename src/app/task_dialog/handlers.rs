use super::*;
use crate::app::RelayApp;
use crate::app::animation::OverlayKind;
use crate::app::description_edit::apply_description_action;
use crate::logic::date_key::parse_date_key;
use crate::logic::date_picker::{month_or_today, shift_month};
use crate::logic::limits::{MAX_TASK_TITLE_CHARS, clamp_chars};
use crate::logic::recurrence::get_weekday_of_date_key;
use iced::widget::text_editor;

impl RelayApp {
    pub fn task_dialog(&self) -> Option<&TaskDialogState> {
        self.task_dialog.as_ref()
    }

    pub fn pending_delete_task(&self) -> Option<&str> {
        self.pending_delete_task.as_deref()
    }

    pub(in crate::app) fn close_task_dialog(&mut self) {
        if self.task_dialog.is_some() && !self.animations.overlay_closing(OverlayKind::TaskDialog) {
            self.animations.close_overlay(OverlayKind::TaskDialog);
        }
    }

    pub(in crate::app) fn on_task_dialog_title_changed(&mut self, title: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.title = clamp_chars(&title, MAX_TASK_TITLE_CHARS);
            dialog.error = None;
        }
    }

    pub(in crate::app) fn on_task_dialog_description_action(
        &mut self,
        action: text_editor::Action,
    ) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            apply_description_action(&mut dialog.description, action);
        }
    }

    pub(in crate::app) fn toggle_task_dialog_dropdown(&mut self, dropdown: TaskDialogDropdown) {
        let today = self.today.clone();
        if let Some(dialog) = self.task_dialog.as_mut() {
            let opening = dialog.open_dropdown != Some(dropdown);
            dialog.open_dropdown = opening.then_some(dropdown);
            if !opening {
                return;
            }
            match dropdown {
                TaskDialogDropdown::DueDate => {
                    dialog.due_picker_month = month_or_today(&dialog.due_date, &today);
                }
                TaskDialogDropdown::RepeatEndDate => {
                    dialog.repeat_end_picker_month =
                        month_or_today(&dialog.recurrence.end_date, &today);
                }
                TaskDialogDropdown::List
                | TaskDialogDropdown::Repeat
                | TaskDialogDropdown::DueTime
                | TaskDialogDropdown::Reminder => {}
            }
        }
    }

    pub(in crate::app) fn shift_task_dialog_due_month(&mut self, delta: i32) {
        let today = self.today.clone();
        if let Some(dialog) = self.task_dialog.as_mut() {
            let base = month_or_today(&dialog.due_picker_month, &today);
            dialog.due_picker_month = shift_month(&base, delta);
        }
    }

    pub(in crate::app) fn shift_task_dialog_repeat_end_month(&mut self, delta: i32) {
        let today = self.today.clone();
        if let Some(dialog) = self.task_dialog.as_mut() {
            let base = month_or_today(&dialog.repeat_end_picker_month, &today);
            dialog.repeat_end_picker_month = shift_month(&base, delta);
        }
    }

    pub(in crate::app) fn close_task_dialog_dropdown(&mut self) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.open_dropdown = None;
        }
    }

    pub(in crate::app) fn select_task_dialog_list(&mut self, list_id: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.list_id = list_id;
            dialog.open_dropdown = None;
            dialog.error = None;
        }
    }

    pub(in crate::app) fn set_task_dialog_due_date(&mut self, value: String) {
        let today = self.today.clone();
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        dialog.due_date = value;
        dialog.open_dropdown = None;
        dialog.error = None;
        if parse_date_key(dialog.due_date.trim()).is_some() {
            dialog.due_picker_month = month_or_today(&dialog.due_date, &today);
        }
        if dialog.due_date.trim().is_empty() {
            dialog.due_time.clear();
        }
        if parse_date_key(dialog.due_date.trim()).is_none() || dialog.due_time.trim().is_empty() {
            dialog.clear_reminder();
        }
        if dialog.recurrence.is_weekly() && !dialog.weekdays_touched {
            let base = if dialog.due_date.trim().is_empty() {
                today.as_str()
            } else {
                dialog.due_date.trim()
            };
            if let Ok(weekday) = get_weekday_of_date_key(base) {
                dialog.recurrence.weekdays = vec![weekday];
            }
        }
    }
}
