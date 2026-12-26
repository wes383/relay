use iced::Task;

use crate::app::{Message, RelayApp};

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::TrayOpen
            | Message::TrayQuickCapture
            | Message::TrayQuit
            | Message::GlobalQuickCapture
            | Message::SettingsSetCloseToTray(..)
            | Message::SettingsSetAutostart(..)
            | Message::SettingsSetGlobalQuickCapture(..)
    )
}

impl RelayApp {
    pub(super) fn platform_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TrayOpen => self.tray_open(),
            Message::TrayQuickCapture | Message::GlobalQuickCapture => {
                self.platform_quick_capture()
            }
            Message::TrayQuit => self.tray_quit(),
            Message::SettingsSetCloseToTray(enabled) => {
                self.set_close_to_tray(enabled);
                Task::none()
            }
            Message::SettingsSetAutostart(enabled) => {
                self.set_autostart(enabled);
                Task::none()
            }
            Message::SettingsSetGlobalQuickCapture(enabled) => {
                self.set_global_quick_capture(enabled);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
