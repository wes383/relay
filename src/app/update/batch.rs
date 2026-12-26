use iced::Task;

use crate::app::{Message, RelayApp};

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::ModifiersChanged(..)
            | Message::BatchClear
            | Message::BatchSelectAll
            | Message::BatchMarkDone
            | Message::BatchMarkIncomplete
            | Message::BatchSetPriority(..)
            | Message::BatchMoveToList(..)
            | Message::BatchMenuToggle(..)
            | Message::BatchMenuClose
            | Message::BatchRequestDelete
            | Message::BatchConfirmDelete
            | Message::BatchCancelDelete
    )
}

impl RelayApp {
    pub(super) fn batch_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ModifiersChanged(modifiers) => self.set_modifiers(modifiers),
            Message::BatchClear => self.clear_batch_selection(),
            Message::BatchSelectAll => self.batch_select_all(),
            Message::BatchMarkDone => self.batch_mark_done(true),
            Message::BatchMarkIncomplete => self.batch_mark_done(false),
            Message::BatchSetPriority(priority) => self.batch_set_priority(priority),
            Message::BatchMoveToList(list_id) => self.batch_move_to_list(&list_id),
            Message::BatchMenuToggle(menu) => self.batch_toggle_menu(menu),
            Message::BatchMenuClose => self.batch_close_menu(),
            Message::BatchRequestDelete => self.batch_request_delete(),
            Message::BatchConfirmDelete => self.batch_confirm_delete(),
            Message::BatchCancelDelete => self.batch_cancel_delete(),
            _ => unreachable!("message routed to matching variant group"),
        }
        Task::none()
    }
}
