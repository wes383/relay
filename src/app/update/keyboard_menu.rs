use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::Escape
            | Message::EscapeKey { .. }
            | Message::MenuMove(..)
            | Message::MenuHorizontal(..)
            | Message::MenuActivate
            | Message::MenuTypeahead(..)
            | Message::MenuContext
            | Message::FocusCycle { .. }
            | Message::InputModalityChanged(..)
            | Message::ImeInput(..)
            | Message::ShortcutComplete
    )
}

impl RelayApp {
    pub(super) fn keyboard_menu_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Escape => {
                self.handle_escape();
                Task::none()
            }
            Message::EscapeKey { widget_handled } => {
                self.handle_escape_key(widget_handled);
                Task::none()
            }
            Message::MenuMove(delta) => self.handle_menu_move(delta),
            Message::MenuHorizontal(delta) => {
                self.handle_menu_horizontal(delta);
                Task::none()
            }
            Message::MenuActivate => self.handle_menu_activate(),
            Message::MenuTypeahead(ch) => self.handle_menu_typeahead(ch),
            Message::MenuContext => {
                self.handle_menu_context_key();
                Task::none()
            }
            Message::FocusCycle { backwards } => self.handle_focus_cycle(backwards),
            Message::InputModalityChanged(keyboard) => {
                self.keyboard_modality = keyboard;
                if !keyboard {
                    self.sidebar_focus = None;
                }
                Task::none()
            }
            Message::ImeInput(event) => {
                self.handle_ime_event(&event);
                Task::none()
            }
            Message::ShortcutComplete => self.handle_shortcut_complete(),
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
