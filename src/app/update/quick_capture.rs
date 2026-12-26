use iced::Task;

use crate::app::{Message, RelayApp};

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::QuickCaptureInputChanged(..)
            | Message::QuickCaptureSubmit
            | Message::QuickCaptureClose
            | Message::QuickCaptureWindowOpened(..)
            | Message::QuickCaptureFocusChanged { .. }
            | Message::WindowEscape { .. }
            | Message::WindowCloseRequested(..)
            | Message::WindowClosed(..)
    )
}

impl RelayApp {
    pub(super) fn quick_capture_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::QuickCaptureInputChanged(input) => self.on_quick_capture_input(input),
            Message::QuickCaptureSubmit => self.submit_quick_capture(),
            Message::QuickCaptureClose => self.close_quick_capture_window(),
            Message::QuickCaptureWindowOpened(id) => self.on_quick_capture_window_opened(id),
            Message::QuickCaptureFocusChanged { window, focused } => {
                self.handle_quick_capture_focus(window, focused)
            }
            Message::WindowEscape {
                window,
                widget_handled,
            } => self.handle_window_escape(window, widget_handled),
            Message::WindowCloseRequested(id) => self.handle_window_close_requested(id),
            Message::WindowClosed(id) => {
                self.on_quick_capture_window_closed(id);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
