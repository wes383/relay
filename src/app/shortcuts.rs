//! Global keyboard shortcuts, IME escape routing, and task completion.

use iced::keyboard::{Event as KeyboardEvent, Key};
use iced::{Event, Task, event, keyboard::key::Named, mouse, window};

use super::{Message, RelayApp};

pub(super) fn shortcut_event(
    event: Event,
    status: event::Status,
    window: window::Id,
) -> Option<Message> {
    let ignored = status == event::Status::Ignored;
    match event {
        Event::InputMethod(ime_event) => Some(Message::ImeInput(ime_event)),
        Event::Keyboard(KeyboardEvent::ModifiersChanged(modifiers)) => {
            Some(Message::ModifiersChanged(modifiers))
        }
        Event::Window(window::Event::Unfocused) => Some(Message::ModifiersChanged(
            iced::keyboard::Modifiers::default(),
        )),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Back)) => {
            Some(Message::NavigateBack)
        }
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Forward)) => {
            Some(Message::NavigateForward)
        }
        Event::Mouse(mouse::Event::ButtonPressed(_)) => Some(Message::InputModalityChanged(false)),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) => Some(Message::WindowEscape {
            window,
            widget_handled: !ignored,
        }),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        }) if ignored => Some(Message::FocusCycle {
            backwards: modifiers.shift(),
        }),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowLeft),
            modifiers,
            ..
        }) if ignored && modifiers.alt() && !modifiers.control() && !modifiers.logo() => {
            Some(Message::NavigateBack)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowRight),
            modifiers,
            ..
        }) if ignored && modifiers.alt() && !modifiers.control() && !modifiers.logo() => {
            Some(Message::NavigateForward)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Character(value),
            modifiers,
            ..
        }) if ignored
            && modifiers.logo()
            && !modifiers.alt()
            && !modifiers.control()
            && !modifiers.shift()
            && value.eq_ignore_ascii_case("[") =>
        {
            Some(Message::NavigateBack)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Character(value),
            modifiers,
            ..
        }) if ignored
            && modifiers.logo()
            && !modifiers.alt()
            && !modifiers.control()
            && !modifiers.shift()
            && value.eq_ignore_ascii_case("]") =>
        {
            Some(Message::NavigateForward)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Character(value),
            modifiers,
            ..
        }) if (modifiers.control() || modifiers.logo())
            && !modifiers.alt()
            && value.eq_ignore_ascii_case("k") =>
        {
            Some(Message::CommandPaletteOpen)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::Enter),
            modifiers,
            ..
        }) if modifiers.control() || modifiers.logo() => Some(Message::ShortcutComplete),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Character(value),
            modifiers,
            ..
        }) if ignored
            && (modifiers.control() || modifiers.logo())
            && !modifiers.alt()
            && value.eq_ignore_ascii_case("a") =>
        {
            Some(Message::BatchSelectAll)
        }
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowDown),
            ..
        }) if ignored => Some(Message::MenuMove(1)),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowUp),
            ..
        }) if ignored => Some(Message::MenuMove(-1)),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowRight),
            ..
        }) if ignored => Some(Message::MenuHorizontal(1)),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ArrowLeft),
            ..
        }) if ignored => Some(Message::MenuHorizontal(-1)),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::Enter),
            ..
        }) if ignored => Some(Message::MenuActivate),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::ContextMenu),
            ..
        }) if ignored => Some(Message::MenuContext),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Named(Named::F10),
            modifiers,
            ..
        }) if ignored && modifiers.shift() => Some(Message::MenuContext),
        Event::Keyboard(KeyboardEvent::KeyPressed {
            key: Key::Character(value),
            modifiers,
            ..
        }) if ignored && !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            let mut chars = value.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) if !ch.is_control() => Some(Message::MenuTypeahead(ch)),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn inspector_blur_event(
    event: Event,
    _status: event::Status,
    _window: window::Id,
) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
            Some(Message::InspectorBlurCheck)
        }
        _ => None,
    }
}

impl RelayApp {
    pub(super) fn handle_shortcut_complete(&mut self) -> Task<Message> {
        if self.any_drag_session_active() {
            return Task::none();
        }
        if self.task_dialog.is_some()
            || self.pending_delete_task.is_some()
            || self.list_dialog.is_some()
            || self.pending_delete_list.is_some()
            || self.command_palette.is_some()
            || self.quick_add.is_some()
            || self.context_menu.is_some()
        {
            return Task::none();
        }
        if self.inspector.popover.is_some() {
            return Task::none();
        }
        if self.inspector.description_draft.is_some() {
            self.commit_description_edit();
            return Task::none();
        }
        if self.inspector.title_draft.is_some() {
            self.submit_title_edit();
            return Task::none();
        }
        self.commit_inspector_edits();
        let Some(task_id) = self.selected_task_id.clone() else {
            return Task::none();
        };
        self.toggle_task(&task_id);
        Task::none()
    }
}
