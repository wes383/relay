use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::ContextMenuOpenTask { .. }
            | Message::ContextMenuOpenList { .. }
            | Message::ContextMenuOpenBatch { .. }
            | Message::ContextMenuSubmenu(..)
            | Message::ContextMenuAction(..)
            | Message::ContextMenuClose
    )
}

impl RelayApp {
    pub(super) fn context_menu_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ContextMenuOpenTask { task_id, position } => {
                self.open_task_context_menu(task_id, position);
                Task::none()
            }
            Message::ContextMenuOpenList { list_id, position } => {
                self.open_list_context_menu(list_id, position);
                Task::none()
            }
            Message::ContextMenuOpenBatch { position } => {
                self.open_batch_context_menu(position);
                Task::none()
            }
            Message::ContextMenuSubmenu(submenu) => {
                self.set_context_submenu(submenu);
                Task::none()
            }
            Message::ContextMenuAction(action) => self.handle_context_menu_action(action),
            Message::ContextMenuClose => {
                self.close_context_menu();
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
