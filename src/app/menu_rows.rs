//! Topmost roving-menu resolution and non-context row tables.

use super::animation::OverlayKind;
use super::menu_scope::{MenuRows, MenuScope};
use super::settings::SettingsMenu;
use super::{Message, RelayApp, TaskDialogDropdown, ToolbarMenu};
use crate::logic::date_format::{DATE_FORMAT_PREFERENCES, DateFieldOrder};
use crate::logic::i18n::LOCALE_OPTIONS;
use crate::logic::recurrence::get_recurrence_preset_options;
use crate::logic::startup::{STARTUP_VIEW_OPTIONS, StartupView, VIEW_MODE_OPTIONS};
use crate::logic::theme::THEME_PREFERENCES;
use crate::logic::time_format::{TIME_FORMAT_PREFERENCES, TimeFormatPreference};
use crate::logic::week_start::{WEEK_START_OPTIONS, WeekStart};
use crate::logic::workspace_data::ViewMode;
use crate::strings::messages;

impl RelayApp {
    /// Topmost menu driven by directional keyboard roving (command palette is separate).
    pub(crate) fn active_menu_scope(&self) -> Option<MenuScope> {
        if self.command_palette.is_some()
            && !self.animations.overlay_closing(OverlayKind::CommandPalette)
        {
            return None;
        }
        if self.context_menu.is_some() && !self.context_menu_closing() {
            return Some(
                if self
                    .context_menu
                    .as_ref()
                    .and_then(|s| s.open_submenu)
                    .is_some()
                {
                    MenuScope::ContextSubmenu
                } else {
                    MenuScope::ContextMain
                },
            );
        }
        if self.task_dialog.is_some() && !self.animations.overlay_closing(OverlayKind::TaskDialog) {
            return match self.task_dialog.as_ref().and_then(|d| d.open_dropdown) {
                Some(TaskDialogDropdown::List) => Some(MenuScope::TaskDialogList),
                Some(TaskDialogDropdown::Repeat) => Some(MenuScope::TaskDialogRepeat),
                Some(TaskDialogDropdown::Reminder) => Some(MenuScope::TaskDialogReminder),
                _ => None,
            };
        }
        if self.list_dialog.is_some()
            || self.pending_delete_list.is_some()
            || self.pending_delete_task.is_some()
        {
            return None;
        }
        if let Some(menu) = self.settings_menu {
            return Some(MenuScope::SettingsSelect(menu));
        }
        if self.inspector.menu_open {
            return Some(MenuScope::InspectorMenu);
        }
        if self.list_menu_open.is_some() {
            return Some(MenuScope::ListMenu);
        }
        match self.toolbar_menu {
            Some(ToolbarMenu::Group) => Some(MenuScope::ToolbarGroup),
            Some(ToolbarMenu::Sort) => Some(MenuScope::ToolbarSort),
            None => None,
        }
    }

    pub(crate) fn menu_rows(&self, scope: MenuScope) -> MenuRows {
        match scope {
            MenuScope::ListMenu => self
                .list_menu_open
                .as_deref()
                .map(|list_id| MenuRows::from_entries(&self.list_menu_entries(list_id)))
                .unwrap_or_else(MenuRows::empty),
            MenuScope::ToolbarGroup => {
                MenuRows::from_entries(&self.toolbar_menu_entries(ToolbarMenu::Group))
            }
            MenuScope::ToolbarSort => {
                MenuRows::from_entries(&self.toolbar_menu_entries(ToolbarMenu::Sort))
            }
            MenuScope::InspectorMenu => MenuRows::from_entries(&self.inspector_menu_entries()),
            MenuScope::SettingsSelect(menu) => self.settings_menu_rows(menu),
            MenuScope::TaskDialogList => {
                let Some(dialog) = &self.task_dialog else {
                    return MenuRows::empty();
                };
                MenuRows::from_select_options(
                    self.data
                        .lists
                        .iter()
                        .map(|list| {
                            let is_sel = list.id == dialog.list_id;
                            (
                                list.name.clone(),
                                Message::TaskDialogListSelected(list.id.clone()),
                                is_sel,
                            )
                        })
                        .collect(),
                )
            }
            MenuScope::TaskDialogRepeat => {
                let Some(dialog) = &self.task_dialog else {
                    return MenuRows::empty();
                };
                MenuRows::from_select_options(
                    get_recurrence_preset_options(self.settings.locale)
                        .into_iter()
                        .map(|option| {
                            let is_sel = option.id == dialog.recurrence.preset;
                            (
                                option.label.to_owned(),
                                Message::TaskDialogRepeatPreset(option.id),
                                is_sel,
                            )
                        })
                        .collect(),
                )
            }
            MenuScope::TaskDialogReminder => {
                let Some(dialog) = &self.task_dialog else {
                    return MenuRows::empty();
                };
                MenuRows::from_select_options(
                    crate::logic::reminder::reminder_select_choices(self.settings.locale)
                        .into_iter()
                        .map(|(choice, label)| {
                            let is_sel = choice == dialog.reminder_choice;
                            (
                                label.to_owned(),
                                Message::TaskDialogReminderSelected(choice),
                                is_sel,
                            )
                        })
                        .collect(),
                )
            }
            MenuScope::ContextMain => self.context_main_rows(),
            MenuScope::ContextSubmenu => self.context_submenu_rows(),
        }
    }

    fn settings_menu_rows(&self, menu: SettingsMenu) -> MenuRows {
        let ms = messages(self.settings.locale).settings;
        match menu {
            SettingsMenu::Language => MenuRows::from_select_options(
                LOCALE_OPTIONS
                    .iter()
                    .map(|option| {
                        (
                            option.label.to_owned(),
                            Message::SettingsSetLocale(option.value),
                            option.value == self.settings.locale,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::Theme => MenuRows::from_select_options(
                THEME_PREFERENCES
                    .iter()
                    .map(|option| {
                        let label = match option {
                            crate::logic::theme::ThemePreference::Light => ms.theme_options.light,
                            crate::logic::theme::ThemePreference::Dark => ms.theme_options.dark,
                            crate::logic::theme::ThemePreference::System => ms.theme_options.system,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetTheme(*option),
                            *option == self.settings.theme,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::DateFormat => MenuRows::from_select_options(
                DATE_FORMAT_PREFERENCES
                    .iter()
                    .map(|option| {
                        let label = match option {
                            DateFieldOrder::Ymd => ms.date_format_options.ymd,
                            DateFieldOrder::Mdy => ms.date_format_options.mdy,
                            DateFieldOrder::Dmy => ms.date_format_options.dmy,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetDateFormat(*option),
                            *option == self.settings.date_format,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::TimeFormat => MenuRows::from_select_options(
                TIME_FORMAT_PREFERENCES
                    .iter()
                    .map(|option| {
                        let label = match option {
                            TimeFormatPreference::H24 => ms.time_format_options.h24,
                            TimeFormatPreference::H12 => ms.time_format_options.h12,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetTimeFormat(*option),
                            *option == self.settings.time_format,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::WeekStart => MenuRows::from_select_options(
                WEEK_START_OPTIONS
                    .iter()
                    .map(|option| {
                        let label = match option {
                            WeekStart::Sunday => ms.week_start_options.sunday,
                            WeekStart::Monday => ms.week_start_options.monday,
                            WeekStart::Saturday => ms.week_start_options.saturday,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetWeekStart(*option),
                            *option == self.settings.week_start,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::StartupView => MenuRows::from_select_options(
                STARTUP_VIEW_OPTIONS
                    .iter()
                    .map(|option| {
                        let label = match option {
                            StartupView::All => ms.open_on_launch_options.all,
                            StartupView::Today => ms.open_on_launch_options.today,
                            StartupView::LastVisited => ms.open_on_launch_options.last_visited,
                            StartupView::List => ms.open_on_launch_options.list,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetStartupView(*option),
                            *option == self.settings.startup_view,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::StartupList => MenuRows::from_select_options(
                self.data
                    .lists
                    .iter()
                    .map(|list| {
                        let selected = Some(list.id.as_str()) == self.startup_list_selection();
                        (
                            list.name.clone(),
                            Message::SettingsSetStartupList(list.id.clone()),
                            selected,
                        )
                    })
                    .collect(),
            ),
            SettingsMenu::DefaultLayout => MenuRows::from_select_options(
                VIEW_MODE_OPTIONS
                    .iter()
                    .map(|option| {
                        let label = match option {
                            ViewMode::List => ms.default_layout_options.list,
                            ViewMode::Board => ms.default_layout_options.board,
                            ViewMode::Calendar => ms.default_layout_options.calendar,
                        };
                        (
                            label.to_owned(),
                            Message::SettingsSetDefaultViewMode(*option),
                            *option == self.settings.default_view_mode,
                        )
                    })
                    .collect(),
            ),
        }
    }
}
