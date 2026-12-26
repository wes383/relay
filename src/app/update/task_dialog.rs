use crate::app::{Message, RelayApp};
use crate::ui::workspace::date_picker::TASK_DIALOG_DUE_TIME_IDS;
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::StartNewTask
            | Message::StartNewTaskForView
            | Message::StartGroupNewTask(..)
            | Message::TaskDialogTitleChanged(..)
            | Message::TaskDialogDescriptionAction(..)
            | Message::TaskDialogListToggle
            | Message::TaskDialogListSelected(..)
            | Message::TaskDialogDueDateChanged(..)
            | Message::TaskDialogDuePickerToggle
            | Message::TaskDialogDueMonthShift(..)
            | Message::TaskDialogDueTimeChanged(..)
            | Message::TaskDialogDueTimePickerToggle
            | Message::TaskDialogRepeatToggle
            | Message::TaskDialogRepeatPreset(..)
            | Message::TaskDialogRepeatFreq(..)
            | Message::TaskDialogRepeatInterval(..)
            | Message::TaskDialogRepeatWeekday(..)
            | Message::TaskDialogRepeatStop(..)
            | Message::TaskDialogRepeatEndDate(..)
            | Message::TaskDialogRepeatEndPickerToggle
            | Message::TaskDialogRepeatEndMonthShift(..)
            | Message::TaskDialogRepeatCount(..)
            | Message::TaskDialogPrioritySelected(..)
            | Message::TaskDialogReminderToggle
            | Message::TaskDialogReminderSelected(..)
            | Message::TaskDialogReminderCustomChanged(..)
            | Message::TaskDialogDropdownClose
            | Message::TaskDialogSubmit
            | Message::TaskDialogCancel
            | Message::ToggleTask(..)
    )
}

impl RelayApp {
    pub(super) fn task_dialog_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartNewTask => self.start_new_task(),
            Message::StartNewTaskForView => self.start_new_task_for_view(),
            Message::StartGroupNewTask(group_id) => self.start_group_new_task(&group_id),
            Message::TaskDialogTitleChanged(title) => {
                self.on_task_dialog_title_changed(title);
                Task::none()
            }
            Message::TaskDialogDescriptionAction(action) => {
                self.on_task_dialog_description_action(action);
                Task::none()
            }
            Message::TaskDialogListToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::List);
                Task::none()
            }
            Message::TaskDialogListSelected(list_id) => {
                self.select_task_dialog_list(list_id);
                Task::none()
            }
            Message::TaskDialogDueDateChanged(value) => {
                self.set_task_dialog_due_date(value);
                Task::none()
            }
            Message::TaskDialogDuePickerToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::DueDate);
                Task::none()
            }
            Message::TaskDialogDueMonthShift(delta) => {
                self.shift_task_dialog_due_month(delta);
                Task::none()
            }
            Message::TaskDialogDueTimeChanged(value) => {
                self.set_task_dialog_due_time(value);
                Task::none()
            }
            Message::TaskDialogDueTimePickerToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::DueTime);
                let opened_value = self
                    .task_dialog
                    .as_ref()
                    .filter(|dialog| {
                        dialog.open_dropdown == Some(crate::app::TaskDialogDropdown::DueTime)
                    })
                    .map(|dialog| dialog.due_time.clone());
                match opened_value {
                    Some(value) => crate::app::time_picker::scroll_task(
                        TASK_DIALOG_DUE_TIME_IDS,
                        &value,
                        self.settings.time_format,
                    ),
                    None => Task::none(),
                }
            }
            Message::TaskDialogRepeatToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::Repeat);
                Task::none()
            }
            Message::TaskDialogRepeatPreset(preset) => {
                self.choose_task_dialog_repeat_preset(preset);
                Task::none()
            }
            Message::TaskDialogRepeatFreq(freq) => {
                self.choose_task_dialog_repeat_freq(freq);
                Task::none()
            }
            Message::TaskDialogRepeatInterval(value) => {
                self.set_task_dialog_repeat_interval(value);
                Task::none()
            }
            Message::TaskDialogRepeatWeekday(weekday) => {
                self.toggle_task_dialog_weekday(weekday);
                Task::none()
            }
            Message::TaskDialogRepeatStop(mode) => {
                self.choose_task_dialog_repeat_stop(mode);
                Task::none()
            }
            Message::TaskDialogRepeatEndDate(value) => {
                self.set_task_dialog_repeat_end_date(value);
                Task::none()
            }
            Message::TaskDialogRepeatEndPickerToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::RepeatEndDate);
                Task::none()
            }
            Message::TaskDialogRepeatEndMonthShift(delta) => {
                self.shift_task_dialog_repeat_end_month(delta);
                Task::none()
            }
            Message::TaskDialogRepeatCount(value) => {
                self.set_task_dialog_repeat_count(value);
                Task::none()
            }
            Message::TaskDialogPrioritySelected(priority) => {
                self.select_task_dialog_priority(priority);
                Task::none()
            }
            Message::TaskDialogReminderToggle => {
                self.toggle_task_dialog_dropdown(crate::app::TaskDialogDropdown::Reminder);
                Task::none()
            }
            Message::TaskDialogReminderSelected(choice) => {
                self.select_task_dialog_reminder(choice);
                Task::none()
            }
            Message::TaskDialogReminderCustomChanged(value) => {
                self.change_task_dialog_reminder_custom(value);
                Task::none()
            }
            Message::TaskDialogDropdownClose => {
                self.close_task_dialog_dropdown();
                Task::none()
            }
            Message::TaskDialogSubmit => {
                self.submit_task_dialog();
                Task::none()
            }
            Message::TaskDialogCancel => {
                self.close_task_dialog();
                Task::none()
            }
            Message::ToggleTask(task_id) => {
                self.commit_inspector_edits();
                self.toggle_task(&task_id);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
