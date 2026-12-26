use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::QuickAddOpen
            | Message::QuickAddOpenDetails
            | Message::QuickAddClose
            | Message::QuickAddInputChanged(..)
            | Message::QuickAddSubmit
    )
}

impl RelayApp {
    pub(super) fn quick_add_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::QuickAddOpen => self.open_quick_add(),
            Message::QuickAddOpenDetails => self.open_quick_add_details(),
            Message::QuickAddClose => {
                self.close_quick_add();
                Task::none()
            }
            Message::QuickAddInputChanged(input) => self.on_quick_add_input(input),
            Message::QuickAddSubmit => self.submit_quick_add(),
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
