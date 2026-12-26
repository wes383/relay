use crate::app::{Message, RelayApp};
use iced::Task;
use iced::widget::operation;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::InspectorPopoverOpen(..)
            | Message::InspectorPopoverClose
            | Message::InspectorListSelected(..)
            | Message::InspectorPrioritySelected(..)
            | Message::InspectorReminderSelected(..)
            | Message::InspectorReminderCustomChanged(..)
            | Message::InspectorReminderCustomSave
            | Message::InspectorSubtaskStart
            | Message::InspectorSubtaskTitleChanged(..)
            | Message::InspectorSubtaskSubmit
            | Message::InspectorSubtaskCancel
            | Message::InspectorBlurCheck
            | Message::InspectorTitleBlurResult(..)
            | Message::InspectorDescriptionBlurResult(..)
            | Message::InspectorSubtaskBlurResult(..)
            | Message::InspectorSubtaskToggled(..)
            | Message::InspectorSubtaskDeleted(..)
    )
}

impl RelayApp {
    pub(super) fn inspector_fields_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::InspectorPopoverOpen(popover) => {
                self.open_inspector_popover(popover);
                Task::none()
            }
            Message::InspectorPopoverClose => {
                self.inspector.popover = None;
                self.inspector.recurrence_end_picker_open = false;
                self.inspector.due_time_picker_open = false;
                self.inspector.completed_time_picker_open = false;
                Task::none()
            }
            Message::InspectorListSelected(list_id) => {
                self.select_inspector_list(list_id);
                Task::none()
            }
            Message::InspectorPrioritySelected(priority) => {
                self.select_inspector_priority(priority);
                Task::none()
            }
            Message::InspectorReminderSelected(lead_minutes) => {
                self.select_inspector_reminder(lead_minutes);
                Task::none()
            }
            Message::InspectorReminderCustomChanged(value) => {
                self.change_inspector_reminder_custom(value);
                Task::none()
            }
            Message::InspectorReminderCustomSave => {
                self.save_inspector_reminder_custom();
                Task::none()
            }
            Message::InspectorSubtaskStart => self.start_subtask_add(),
            Message::InspectorSubtaskTitleChanged(value) => {
                self.inspector.subtask_title = value;
                Task::none()
            }
            Message::InspectorSubtaskSubmit => self.submit_subtask_add(),
            Message::InspectorSubtaskCancel => {
                self.cancel_subtask_add();
                Task::none()
            }
            Message::InspectorBlurCheck => {
                let mut checks: Vec<Task<Message>> = Vec::new();
                if self.inspector.title_draft.is_some() {
                    checks.push(
                        operation::is_focused(crate::app::inspector_title_input_id())
                            .map(Message::InspectorTitleBlurResult),
                    );
                }
                if self.inspector.description_draft.is_some() {
                    checks.push(
                        operation::is_focused(crate::app::inspector_description_id())
                            .map(Message::InspectorDescriptionBlurResult),
                    );
                }
                if self.inspector.subtask_adding && self.inspector.subtask_title.trim().is_empty() {
                    checks.push(
                        operation::is_focused(crate::app::inspector_subtask_input_id())
                            .map(Message::InspectorSubtaskBlurResult),
                    );
                }
                if checks.is_empty() {
                    Task::none()
                } else {
                    Task::batch(checks)
                }
            }
            Message::InspectorTitleBlurResult(focused) => {
                if !focused && self.inspector.title_draft.is_some() {
                    self.submit_title_edit();
                }
                Task::none()
            }
            Message::InspectorDescriptionBlurResult(focused) => {
                if !focused && self.inspector.description_draft.is_some() {
                    self.commit_description_edit();
                }
                Task::none()
            }
            Message::InspectorSubtaskBlurResult(focused) => {
                if !focused
                    && self.inspector.subtask_adding
                    && self.inspector.subtask_title.trim().is_empty()
                {
                    self.cancel_subtask_add();
                }
                Task::none()
            }
            Message::InspectorSubtaskToggled(subtask_id) => {
                self.toggle_subtask(&subtask_id);
                Task::none()
            }
            Message::InspectorSubtaskDeleted(subtask_id) => {
                self.delete_subtask(&subtask_id);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
