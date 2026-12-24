use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::CommandPaletteOpen
            | Message::CommandPaletteClose
            | Message::CommandPaletteQueryChanged(..)
            | Message::CommandPaletteHover(..)
            | Message::CommandPaletteMove(..)
            | Message::CommandPaletteSubmit
            | Message::CommandPaletteSelectTask(..)
    )
}

impl RelayApp {
    pub(super) fn palette_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CommandPaletteOpen => self.open_command_palette(),
            Message::CommandPaletteClose => {
                self.close_command_palette();
                Task::none()
            }
            Message::CommandPaletteQueryChanged(query) => self.on_command_palette_query(query),
            Message::CommandPaletteHover(index) => {
                self.hover_command_palette(index);
                Task::none()
            }
            Message::CommandPaletteMove(delta) => self.move_command_palette_selection(delta),
            Message::CommandPaletteSubmit => self.submit_command_palette(),
            Message::CommandPaletteSelectTask(task_id) => {
                self.select_command_palette_task(&task_id)
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
