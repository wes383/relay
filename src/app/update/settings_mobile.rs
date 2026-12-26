use crate::app::{Message, RelayApp};
use iced::Task;

pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::OpenSettings
            | Message::MobileNavOpen
            | Message::MobileNavClose
            | Message::SettingsMenuOpen(..)
            | Message::SettingsMenuClose
            | Message::SettingsSetLocale(..)
            | Message::SettingsSetTheme(..)
            | Message::SettingsSetDateFormat(..)
            | Message::SettingsSetTimeFormat(..)
            | Message::SettingsSetWeekStart(..)
            | Message::SettingsSetStartupView(..)
            | Message::SettingsSetStartupList(..)
            | Message::SettingsSetDefaultViewMode(..)
    )
}

impl RelayApp {
    pub(super) fn settings_mobile_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenSettings => {
                self.open_settings();
                Task::none()
            }
            Message::MobileNavOpen => {
                self.open_mobile_nav();
                Task::none()
            }
            Message::MobileNavClose => {
                self.close_mobile_nav();
                Task::none()
            }
            Message::SettingsMenuOpen(menu) => {
                self.toggle_settings_menu(menu);
                Task::none()
            }
            Message::SettingsMenuClose => {
                self.close_settings_menu();
                Task::none()
            }
            Message::SettingsSetLocale(locale) => {
                self.set_locale(locale);
                Task::none()
            }
            Message::SettingsSetTheme(theme) => {
                self.set_theme(theme);
                Task::none()
            }
            Message::SettingsSetDateFormat(order) => {
                self.set_date_format(order);
                Task::none()
            }
            Message::SettingsSetTimeFormat(format) => {
                self.set_time_format(format);
                Task::none()
            }
            Message::SettingsSetWeekStart(week_start) => {
                self.set_week_start(week_start);
                Task::none()
            }
            Message::SettingsSetStartupView(startup) => {
                self.set_startup_view(startup);
                Task::none()
            }
            Message::SettingsSetStartupList(list_id) => {
                self.set_startup_list(list_id);
                Task::none()
            }
            Message::SettingsSetDefaultViewMode(mode) => {
                self.set_default_view_mode(mode);
                Task::none()
            }
            _ => unreachable!("message routed to matching variant group"),
        }
    }
}
