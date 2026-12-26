//! Desktop platform integration: tray icon, global quick-capture hotkey,
//! launch-at-login state, and hide-to-tray window lifecycle.

use iced::Task;
use iced::widget::operation;

use super::animation::OverlayKind;
use super::{Message, RelayApp};
use crate::logic::i18n::Locale;
use crate::platform::autostart;
use crate::platform::hotkey::HotkeyService;
use crate::platform::tray::TrayService;
use crate::strings::messages;

#[derive(Default)]
pub(crate) struct PlatformState {
    tray: Option<TrayService>,
    hotkey: Option<HotkeyService>,
    /// Window is currently hidden in the tray (`Mode::Hidden`).
    pub window_hidden: bool,
    /// A quick-capture opened while hidden returns to the tray after closing.
    pub return_to_tray: bool,
    /// Launch-at-login registration as reported by the Windows `Run` key.
    pub autostart_enabled: bool,
    /// Tray "Quit" bypasses close-to-tray and runs the normal save flush.
    pub force_exit: bool,
    last_tooltip_epoch: u64,
}

impl RelayApp {
    /// Creates OS services during production boot; no-op for tests/screenshots.
    pub(crate) fn init_platform(&mut self) {
        if !self.boot_config.system_integration {
            return;
        }
        self.platform.autostart_enabled = autostart::is_enabled();
        self.platform.tray = TrayService::new(self.settings.locale);
        self.platform.hotkey = HotkeyService::new(self.settings.global_quick_capture);
        self.sync_tray_tooltip(true);
    }

    /// Re-applies persisted settings (locale, hotkey toggle) after a snapshot load.
    pub(crate) fn sync_platform_settings(&mut self) {
        let locale = self.settings.locale;
        self.platform.sync_locale(locale);
        self.sync_tray_tooltip(true);
        if self.boot_config.system_integration {
            let enabled = self.settings.global_quick_capture;
            if let Some(service) = self.platform.hotkey.as_mut() {
                let _ = service.set_enabled(enabled);
            }
        }
    }

    pub(crate) fn sync_tray_locale(&mut self) {
        let locale = self.settings.locale;
        self.platform.sync_locale(locale);
        self.sync_tray_tooltip(true);
    }

    pub(crate) fn sync_tray_tooltip(&mut self, force: bool) {
        let Some(tray) = self.platform.tray.as_ref() else {
            return;
        };
        if !force && self.platform.last_tooltip_epoch == self.data_epoch {
            return;
        }
        self.platform.last_tooltip_epoch = self.data_epoch;
        let today = self.sidebar_counts().nav.today;
        tray.set_tooltip(self.settings.locale, today);
    }

    pub(crate) fn quick_capture_subscription(&self) -> iced::Subscription<Message> {
        crate::platform::hotkey::quick_capture_subscription()
    }

    pub(crate) fn tray_subscription(&self) -> iced::Subscription<Message> {
        crate::platform::tray::subscription()
    }

    pub(super) fn tray_open(&mut self) -> Task<Message> {
        self.platform.window_hidden = false;
        self.show_main_window()
    }

    /// Brings the window forward and opens the quick-add overlay. When the
    /// window was hidden in the tray, closing quick-add hides it again.
    pub(super) fn platform_quick_capture(&mut self) -> Task<Message> {
        let was_hidden = self.platform.window_hidden;
        let show = self.show_main_window();
        self.platform.window_hidden = false;
        let open = self.open_quick_add();
        if was_hidden && self.quick_add.is_some() {
            self.platform.return_to_tray = true;
        }
        let focus = if self.quick_add.is_some()
            && !self.animations.overlay_closing(OverlayKind::QuickAdd)
        {
            operation::focus(crate::app::quick_add_input_id())
        } else {
            Task::none()
        };
        Task::batch([show, open, focus])
    }

    /// Hides the window again after a tray-triggered quick capture closes.
    pub(super) fn finish_quick_capture(&mut self) -> Task<Message> {
        if !self.platform.return_to_tray {
            return Task::none();
        }
        self.platform.return_to_tray = false;
        self.platform.window_hidden = true;
        self.hide_main_window()
    }

    pub(super) fn tray_quit(&mut self) -> Task<Message> {
        self.platform.force_exit = true;
        self.handle_close_requested()
    }

    pub(super) fn set_close_to_tray(&mut self, enabled: bool) {
        if self.settings.close_to_tray == enabled {
            return;
        }
        self.settings.close_to_tray = enabled;
        self.mark_dirty();
    }

    pub(super) fn set_autostart(&mut self, enabled: bool) {
        if self.platform.autostart_enabled == enabled {
            return;
        }
        let result = if self.boot_config.system_integration {
            autostart::set_enabled(enabled)
        } else {
            Ok(())
        };
        match result {
            Ok(()) => self.platform.autostart_enabled = enabled,
            Err(error) => {
                let title = messages(self.settings.locale).toast.autostart_failed;
                self.push_toast(title, Some(error));
            }
        }
    }

    pub(super) fn set_global_quick_capture(&mut self, enabled: bool) {
        if self.settings.global_quick_capture == enabled {
            return;
        }
        if enabled {
            if self.boot_config.system_integration {
                if self.platform.hotkey.is_none() {
                    self.platform.hotkey = HotkeyService::new(true);
                } else if let Some(service) = self.platform.hotkey.as_mut() {
                    let _ = service.set_enabled(true);
                }
                let registered = self
                    .platform
                    .hotkey
                    .as_ref()
                    .is_some_and(HotkeyService::is_registered);
                if !registered {
                    let title = messages(self.settings.locale).toast.hotkey_failed;
                    self.push_toast(title, None);
                    return;
                }
            }
        } else if let Some(service) = self.platform.hotkey.as_mut() {
            let _ = service.set_enabled(false);
        }
        self.settings.global_quick_capture = enabled;
        self.mark_dirty();
    }

    pub(crate) fn autostart_enabled(&self) -> bool {
        self.platform.autostart_enabled
    }
}

impl PlatformState {
    fn sync_locale(&mut self, locale: Locale) {
        if let Some(tray) = self.tray.as_ref() {
            tray.sync_locale(locale);
        }
    }
}
