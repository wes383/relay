use iced::Task;

use crate::app::{Message, RelayApp};

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::ReminderTimer | Message::NotificationActivated(_)
    )
}

impl RelayApp {
    pub(super) fn reminders_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ReminderTimer => {
                self.process_reminders(true);
                Task::none()
            }
            Message::NotificationActivated(task_id) => self.open_task_from_notification(&task_id),
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
