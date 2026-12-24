use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::SelectTask(..)
            | Message::EditSelectedTask
            | Message::RequestDeleteTask
            | Message::ConfirmDeleteTask
            | Message::CancelDeleteTask
            | Message::InspectorClose
            | Message::InspectorTitleStart
            | Message::InspectorTitleChanged(..)
            | Message::InspectorTitleSubmit
            | Message::InspectorDescriptionStart
            | Message::InspectorDescriptionAction(..)
            | Message::InspectorDescriptionSubmit
    )
}

impl RelayApp {
    pub(super) fn inspector_edit_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectTask(task_id) => {
                self.select_task(&task_id);
                Task::none()
            }
            Message::EditSelectedTask => self.start_edit_selected_task(),
            Message::RequestDeleteTask => {
                self.request_delete_selected_task();
                Task::none()
            }
            Message::ConfirmDeleteTask => {
                self.confirm_delete_task();
                Task::none()
            }
            Message::CancelDeleteTask => {
                self.cancel_delete_task();
                Task::none()
            }
            Message::InspectorClose => {
                self.close_inspector();
                Task::none()
            }
            Message::InspectorTitleStart => self.start_title_edit(),
            Message::InspectorTitleChanged(value) => {
                self.inspector.title_draft = Some(crate::logic::limits::clamp_chars(
                    &value,
                    crate::logic::limits::MAX_TASK_TITLE_CHARS,
                ));
                Task::none()
            }
            Message::InspectorTitleSubmit => {
                self.submit_title_edit();
                Task::none()
            }
            Message::InspectorDescriptionStart => self.start_description_edit(),
            Message::InspectorDescriptionAction(action) => {
                self.on_description_action(action);
                Task::none()
            }
            Message::InspectorDescriptionSubmit => {
                self.commit_description_edit();
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
