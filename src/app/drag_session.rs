//! Single shared pointer-drag session router and subscription entry.

use iced::{Event, Point, event, mouse, window};

use super::{Message, RelayApp};

/// Pure mapping from raw window events to shared drag session messages.
pub(super) fn pointer_message(event: &Event) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(Message::PointerDragMoved(*position))
        }
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::PointerDragEnded)
        }
        Event::Window(window::Event::Unfocused) => Some(Message::PointerDragCancelled),
        _ => None,
    }
}

pub(super) fn pointer_event(
    event: Event,
    _status: event::Status,
    _window: window::Id,
) -> Option<Message> {
    pointer_message(&event)
}

impl RelayApp {
    /// True while any drag session (resize, sidebar list, board, or calendar)
    /// is alive, including before its 5 px movement threshold is crossed.
    pub fn any_drag_session_active(&self) -> bool {
        self.resize_drag.is_some()
            || self.list_drag.is_some()
            || self.board_drag.is_some()
            || self.calendar_drag.is_some()
    }

    pub(super) fn pointer_drag_moved(&mut self, position: Point) {
        if self.resize_drag.is_some() {
            self.update_resize(position.x);
        } else if self.list_drag.is_some() {
            self.update_list_drag(position);
        } else if self.board_drag.is_some() {
            self.update_board_drag(position);
        } else if self.calendar_drag.is_some() {
            self.update_calendar_drag(position);
        }
    }

    pub(super) fn pointer_drag_ended(&mut self) {
        if self.resize_drag.is_some() {
            self.finish_resize();
        } else if self.list_drag.is_some() {
            self.finish_list_drag();
        } else if self.board_drag.is_some() {
            self.finish_board_drag();
        } else if self.calendar_drag.is_some() {
            self.finish_calendar_drag();
        }
    }

    pub(super) fn pointer_drag_cancelled(&mut self) {
        if self.resize_drag.is_some() {
            self.cancel_resize();
        } else if self.list_drag.is_some() {
            self.cancel_list_drag();
        } else if self.board_drag.is_some() {
            self.cancel_board_drag();
        } else if self.calendar_drag.is_some() {
            self.cancel_calendar_drag();
        }
    }

    pub(super) fn cancel_active_drag(&mut self) -> bool {
        if self.any_drag_session_active() {
            self.pointer_drag_cancelled();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::pointer_message;
    use crate::app::Message;
    use iced::{Event, Point, Size, mouse, window};

    #[test]
    fn pointer_message_maps_move_release_and_unfocus_once() {
        assert!(matches!(
            pointer_message(&Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(10.0, 20.0)
            })),
            Some(Message::PointerDragMoved(_))
        ));
        assert!(matches!(
            pointer_message(&Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left
            ))),
            Some(Message::PointerDragEnded)
        ));
        assert!(matches!(
            pointer_message(&Event::Window(window::Event::Unfocused)),
            Some(Message::PointerDragCancelled)
        ));
        assert!(
            pointer_message(&Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Right
            )))
            .is_none()
        );
        assert!(
            pointer_message(&Event::Window(window::Event::Resized(Size::new(
                800.0, 600.0
            ))))
            .is_none()
        );
    }
}
