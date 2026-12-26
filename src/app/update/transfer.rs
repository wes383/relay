use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::ExportRequested
            | Message::ExportFinished(..)
            | Message::ImportRequested
            | Message::ImportPicked(..)
            | Message::ImportConfirmMerge
            | Message::ImportConfirmReplace
            | Message::ImportCancel
    )
}

impl RelayApp {
    pub(super) fn transfer_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ExportRequested => self.export_requested(),
            Message::ExportFinished(result) => self.handle_export_finished(result),
            Message::ImportRequested => self.import_requested(),
            Message::ImportPicked(result) => self.handle_import_picked(result),
            Message::ImportConfirmMerge => {
                self.confirm_import(false);
                Task::none()
            }
            Message::ImportConfirmReplace => {
                self.confirm_import(true);
                Task::none()
            }
            Message::ImportCancel => {
                self.cancel_import();
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
