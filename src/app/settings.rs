//! Settings page state and preference mutation handlers.

use super::RelayApp;
use crate::logic::date_format::DateFieldOrder;
use crate::logic::i18n::Locale;
use crate::logic::theme::ThemePreference;
use crate::logic::time_format::TimeFormatPreference;
use crate::logic::week_start::WeekStart;
use crate::logic::workspace_data::localize_seed_data;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsMenu {
    Language,
    Theme,
    DateFormat,
    TimeFormat,
    WeekStart,
}

impl RelayApp {
    pub(super) fn open_settings(&mut self) {
        self.settings_menu = None;
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        self.calendar_unscheduled_open = false;
        self.commit_inspector_edits();
        self.task_sheet_open = false;
        self.mobile_nav_open = false;
        self.settings_open = true;
    }

    pub(super) fn toggle_settings_menu(&mut self, menu: SettingsMenu) {
        self.settings_menu = if self.settings_menu == Some(menu) {
            None
        } else {
            Some(menu)
        };
    }

    pub(super) fn close_settings_menu(&mut self) {
        self.settings_menu = None;
    }

    pub(super) fn set_locale(&mut self, locale: Locale) {
        self.settings_menu = None;
        if self.settings.locale == locale {
            return;
        }
        let previous = self.settings.locale;
        self.settings.locale = locale;
        self.data = localize_seed_data(&self.data, previous, locale);
        self.mark_dirty();
    }

    pub(super) fn set_theme(&mut self, theme: ThemePreference) {
        self.settings_menu = None;
        if self.settings.theme == theme {
            return;
        }
        self.settings.theme = theme;
        self.mark_dirty();
    }

    pub(super) fn set_date_format(&mut self, order: DateFieldOrder) {
        self.settings_menu = None;
        if self.settings.date_format == order {
            return;
        }
        self.settings.date_format = order;
        self.mark_dirty();
    }

    pub(super) fn set_time_format(&mut self, format: TimeFormatPreference) {
        self.settings_menu = None;
        if self.settings.time_format == format {
            return;
        }
        self.settings.time_format = format;
        self.mark_dirty();
    }

    pub(super) fn set_week_start(&mut self, week_start: WeekStart) {
        self.settings_menu = None;
        if self.settings.week_start == week_start {
            return;
        }
        self.settings.week_start = week_start;
        self.mark_dirty();
    }
}
