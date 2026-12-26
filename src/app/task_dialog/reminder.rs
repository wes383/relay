//! Task dialog reminder choice handlers and submit validation.

use super::{RelayApp, TaskDialogState};
use crate::logic::reminder::{
    ReminderChoice, filter_reminder_minutes_input, parse_custom_reminder_minutes,
};
use crate::strings::messages;

impl TaskDialogState {
    pub(super) fn clear_reminder(&mut self) {
        self.reminder_choice = ReminderChoice::None;
        self.reminder_custom_minutes.clear();
    }
}

impl RelayApp {
    pub(in crate::app) fn select_task_dialog_reminder(&mut self, choice: ReminderChoice) {
        let Some(dialog) = self.task_dialog.as_mut() else {
            return;
        };
        if choice == ReminderChoice::Custom
            && dialog.reminder_custom_minutes.trim().is_empty()
            && let ReminderChoice::MinutesBefore(minutes) = dialog.reminder_choice
        {
            dialog.reminder_custom_minutes = minutes.to_string();
        }
        dialog.reminder_choice = choice;
        dialog.open_dropdown = None;
        dialog.error = None;
    }

    pub(in crate::app) fn change_task_dialog_reminder_custom(&mut self, value: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.reminder_custom_minutes = filter_reminder_minutes_input(&value);
            dialog.error = None;
        }
    }

    /// Resolves the dialog's reminder selection for submit. Custom input that
    /// is not a valid 1–10080 minute value reports the localized error string.
    pub(in crate::app) fn task_dialog_reminder_value(&self) -> Result<Option<u32>, &'static str> {
        let Some(dialog) = self.task_dialog.as_ref() else {
            return Ok(None);
        };
        if dialog.due_date.trim().is_empty() || dialog.due_time.trim().is_empty() {
            return Ok(None);
        }
        match dialog.reminder_choice {
            ReminderChoice::None => Ok(None),
            ReminderChoice::AtDueTime => Ok(Some(0)),
            ReminderChoice::MinutesBefore(minutes) => Ok(Some(minutes)),
            ReminderChoice::Custom => {
                parse_custom_reminder_minutes(&dialog.reminder_custom_minutes)
                    .map(Some)
                    .ok_or(messages(self.settings.locale).reminder.custom_invalid_error)
            }
        }
    }
}
