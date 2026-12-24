use crate::app::{Message, RelayApp};
use crate::ui::workspace::date_picker::{INSPECTOR_COMPLETED_TIME_IDS, INSPECTOR_DUE_TIME_IDS};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::InspectorDueDateChanged(..)
            | Message::InspectorDueMonthShift(..)
            | Message::InspectorDueTimeChanged(..)
            | Message::InspectorDueTimePickerToggle
            | Message::InspectorDueTimePickerClose
            | Message::InspectorDueSave
            | Message::InspectorDueQuick(..)
            | Message::InspectorDueClear
            | Message::InspectorRecurrencePreset(..)
            | Message::InspectorRecurrenceFreq(..)
            | Message::InspectorRecurrenceInterval(..)
            | Message::InspectorRecurrenceWeekday(..)
            | Message::InspectorRecurrenceStop(..)
            | Message::InspectorRecurrenceEndDate(..)
            | Message::InspectorRecurrenceEndPickerToggle
            | Message::InspectorRecurrenceEndPickerClose
            | Message::InspectorRecurrenceEndMonthShift(..)
            | Message::InspectorRecurrenceCount(..)
            | Message::InspectorRecurrenceSave
            | Message::InspectorCompletedDateChanged(..)
            | Message::InspectorCompletedMonthShift(..)
            | Message::InspectorCompletedTimeChanged(..)
            | Message::InspectorCompletedTimePickerToggle
            | Message::InspectorCompletedTimePickerClose
            | Message::InspectorCompletedSetNow
            | Message::InspectorCompletedSave
    )
}

impl RelayApp {
    pub(super) fn inspector_due_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::InspectorDueDateChanged(value) => {
                self.set_inspector_due_date(value);
                Task::none()
            }
            Message::InspectorDueMonthShift(delta) => {
                self.shift_inspector_due_month(delta);
                Task::none()
            }
            Message::InspectorDueTimeChanged(value) => {
                self.inspector.due_time_input = value;
                Task::none()
            }
            Message::InspectorDueTimePickerToggle => {
                if self.toggle_inspector_due_time_picker() {
                    let value = self.inspector.due_time_input.clone();
                    crate::app::time_picker::scroll_task(
                        INSPECTOR_DUE_TIME_IDS,
                        &value,
                        self.settings.time_format,
                    )
                } else {
                    Task::none()
                }
            }
            Message::InspectorDueTimePickerClose => {
                self.inspector.due_time_picker_open = false;
                Task::none()
            }
            Message::InspectorDueSave => {
                self.save_inspector_due();
                Task::none()
            }
            Message::InspectorDueQuick(date) => {
                self.apply_due_quick(date);
                Task::none()
            }
            Message::InspectorDueClear => {
                self.clear_inspector_due();
                Task::none()
            }
            Message::InspectorRecurrencePreset(preset) => {
                self.choose_recurrence_preset(preset);
                Task::none()
            }
            Message::InspectorRecurrenceFreq(freq) => {
                self.choose_recurrence_freq(freq);
                Task::none()
            }
            Message::InspectorRecurrenceInterval(value) => {
                if let Some(draft) = self.inspector.recurrence.as_mut() {
                    draft.custom_interval = value;
                }
                Task::none()
            }
            Message::InspectorRecurrenceWeekday(weekday) => {
                self.toggle_recurrence_weekday(weekday);
                Task::none()
            }
            Message::InspectorRecurrenceStop(mode) => {
                self.choose_recurrence_stop(mode);
                Task::none()
            }
            Message::InspectorRecurrenceEndDate(value) => {
                self.set_inspector_recurrence_end_date(value);
                Task::none()
            }
            Message::InspectorRecurrenceEndPickerToggle => {
                self.toggle_inspector_recurrence_end_picker();
                Task::none()
            }
            Message::InspectorRecurrenceEndPickerClose => {
                self.close_inspector_recurrence_end_picker();
                Task::none()
            }
            Message::InspectorRecurrenceEndMonthShift(delta) => {
                self.shift_inspector_recurrence_end_month(delta);
                Task::none()
            }
            Message::InspectorRecurrenceCount(value) => {
                if let Some(draft) = self.inspector.recurrence.as_mut() {
                    draft.max_occurrences = value;
                }
                Task::none()
            }
            Message::InspectorRecurrenceSave => {
                self.save_recurrence();
                Task::none()
            }
            Message::InspectorCompletedDateChanged(value) => {
                self.set_inspector_completed_date(value);
                Task::none()
            }
            Message::InspectorCompletedMonthShift(delta) => {
                self.shift_inspector_completed_month(delta);
                Task::none()
            }
            Message::InspectorCompletedTimeChanged(value) => {
                self.inspector.completed_time_input = value;
                Task::none()
            }
            Message::InspectorCompletedTimePickerToggle => {
                if self.toggle_inspector_completed_time_picker() {
                    let value = self.inspector.completed_time_input.clone();
                    crate::app::time_picker::scroll_task(
                        INSPECTOR_COMPLETED_TIME_IDS,
                        &value,
                        self.settings.time_format,
                    )
                } else {
                    Task::none()
                }
            }
            Message::InspectorCompletedTimePickerClose => {
                self.inspector.completed_time_picker_open = false;
                Task::none()
            }
            Message::InspectorCompletedSetNow => {
                self.set_inspector_completed_now();
                Task::none()
            }
            Message::InspectorCompletedSave => {
                self.save_inspector_completed();
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
