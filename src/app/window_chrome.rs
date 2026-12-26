//! Window-level chrome state and handlers for the custom undecorated title bar.

use iced::{Point, Subscription, Task, mouse, window};

use super::{Message, RelayApp};
use crate::logic::titlebar::{self, TitlebarDragTracker};
use crate::logic::workspace_data::{NavId, nav_label};
use crate::strings::{APP_NAME, messages};

#[derive(Debug, Default)]
pub(crate) struct WindowChromeState {
    pub window_id: Option<window::Id>,
    pub maximized: bool,
    /// A `window::is_maximized` query is in flight; resize bursts coalesce
    /// into at most one trailing re-query when it returns.
    maximized_query_pending: bool,
    maximized_query_dirty: bool,
    pub drag: TitlebarDragTracker,
    pub cursor_position: Point,
    pub cursor_valid: bool,
}

pub(crate) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::WindowMinimize
            | Message::WindowToggleMaximize
            | Message::WindowMaximizedChanged(_)
            | Message::MainWindowIdObserved(_)
            | Message::MainWindowResized(..)
            | Message::WindowResizeEdge(_)
            | Message::WindowTitlePressed
            | Message::WindowTitlePointerMoved(_)
            | Message::WindowTitleReleased
            | Message::WindowTitleDoubleClicked
            | Message::WindowTitleSystemMenu
    )
}

/// Window controls stay usable on blocking screens (boot, storage recovery, close-flush failure).
pub(crate) fn gate_allowed(message: &Message) -> bool {
    handles(message)
}

pub(crate) fn subscription(drag_pressing: bool) -> Subscription<Message> {
    let opened = iced::event::listen_with(|event, _status, window_id| match event {
        iced::Event::Window(window::Event::Opened { .. } | window::Event::Resized(_)) => {
            Some(Message::MainWindowIdObserved(window_id))
        }
        _ => None,
    });
    if !drag_pressing {
        return opened;
    }
    let active_drag = iced::event::listen_with(|event, _status, _window_id| match event {
        iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(Message::WindowTitlePointerMoved(position))
        }
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
        | iced::Event::Window(window::Event::Unfocused) => Some(Message::WindowTitleReleased),
        _ => None,
    });
    Subscription::batch([opened, active_drag])
}

fn toggle_maximize_task(id: window::Id) -> Task<Message> {
    window::toggle_maximize(id).chain(window::is_maximized(id).map(Message::WindowMaximizedChanged))
}

impl RelayApp {
    pub fn window_maximized(&self) -> bool {
        self.window_chrome.maximized
    }

    pub(crate) fn window_chrome_drag_pressing(&self) -> bool {
        self.window_chrome.drag.is_pressing()
    }

    pub(crate) fn titlebar_context(&self) -> (String, Option<usize>) {
        let m = messages(self.settings.locale);
        if self.settings_open() {
            return (m.settings.title.to_owned(), None);
        }
        if let Some(list_id) = self.active_list_id.as_deref()
            && let Some(list) = self.data.lists.iter().find(|list| list.id == list_id)
        {
            let count = self.sidebar_counts().list_count(list_id);
            return (list.name.clone(), Some(count));
        }
        let counts = self.sidebar_counts();
        let count = match self.active_nav {
            NavId::Today => counts.nav.today,
            NavId::MyTasks => counts.nav.my_tasks,
            NavId::Completed => counts.nav.completed,
        };
        (
            nav_label(self.active_nav, self.settings.locale).to_owned(),
            Some(count),
        )
    }

    pub(crate) fn window_title_text(&self) -> String {
        let (label, _) = self.titlebar_context();
        titlebar::window_title_for(&label, APP_NAME)
    }

    pub(crate) fn apply_main_window_resized(&mut self, size: iced::Size) -> Task<Message> {
        self.window_width = size.width.max(0.0);
        self.window_height = size.height.max(0.0);
        self.enforce_resize_eligibility();
        if self.tier() != crate::logic::layout::LayoutTier::Narrow {
            self.close_mobile_nav();
        }
        self.query_window_maximized()
    }

    pub(crate) fn query_window_maximized(&mut self) -> Task<Message> {
        if self.window_chrome.maximized_query_pending {
            self.window_chrome.maximized_query_dirty = true;
            return Task::none();
        }
        self.window_chrome.maximized_query_pending = true;
        self.window_chrome.maximized_query_dirty = false;
        self.with_main_window(|id| window::is_maximized(id).map(Message::WindowMaximizedChanged))
    }

    /// Brings the main window to the foreground (restoring it if minimized or
    /// hidden in the tray); used by tray activation, quick capture, and
    /// reminder notification clicks.
    pub(crate) fn show_main_window(&self) -> Task<Message> {
        self.with_main_window(|id| {
            Task::batch([
                window::set_mode(id, window::Mode::Windowed),
                window::minimize(id, false),
                window::gain_focus(id),
            ])
        })
    }

    pub(crate) fn hide_main_window(&self) -> Task<Message> {
        self.with_main_window(|id| window::set_mode(id, window::Mode::Hidden))
    }

    pub(crate) fn focus_main_window(&self) -> Task<Message> {
        self.show_main_window()
    }

    fn with_main_window(
        &self,
        action: impl Fn(window::Id) -> Task<Message> + Send + 'static,
    ) -> Task<Message> {
        match self.window_chrome.window_id {
            Some(id) => action(id),
            None => window::oldest().then(move |id| match id {
                Some(id) => action(id),
                None => Task::none(),
            }),
        }
    }

    pub(crate) fn window_chrome_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowMinimize => self.with_main_window(|id| window::minimize(id, true)),
            Message::WindowToggleMaximize => self.with_main_window(toggle_maximize_task),
            Message::WindowMaximizedChanged(maximized) => {
                self.window_chrome.maximized = maximized;
                self.window_chrome.maximized_query_pending = false;
                if self.window_chrome.maximized_query_dirty {
                    self.window_chrome.maximized_query_dirty = false;
                    return self.query_window_maximized();
                }
                Task::none()
            }
            Message::MainWindowIdObserved(id) => {
                if self.window_chrome.window_id.is_some() {
                    // Boot already registered the main window id; ignore events
                    // from the quick-capture window and duplicate notifications.
                    return Task::none();
                }
                self.window_chrome.window_id = Some(id);
                self.query_window_maximized()
            }
            Message::MainWindowResized(id, size) => {
                if self.window_chrome.window_id == Some(id) {
                    self.apply_main_window_resized(size)
                } else {
                    Task::none()
                }
            }
            Message::WindowResizeEdge(direction) => {
                if self.window_chrome.maximized {
                    return Task::none();
                }
                self.with_main_window(move |id| window::drag_resize(id, direction))
            }
            Message::WindowTitlePressed => {
                let state = &mut self.window_chrome;
                let origin = state
                    .cursor_valid
                    .then_some((state.cursor_position.x, state.cursor_position.y));
                state.drag.press(origin);
                Task::none()
            }
            Message::WindowTitlePointerMoved(point) => {
                self.window_chrome.cursor_position = point;
                self.window_chrome.cursor_valid = true;
                if self.window_chrome.drag.move_to((point.x, point.y)) {
                    return self.with_main_window(window::drag);
                }
                Task::none()
            }
            Message::WindowTitleReleased => {
                self.window_chrome.drag.release();
                Task::none()
            }
            Message::WindowTitleDoubleClicked => {
                if self.window_chrome.drag.double_click() {
                    return self.with_main_window(toggle_maximize_task);
                }
                Task::none()
            }
            Message::WindowTitleSystemMenu => self.with_main_window(window::show_system_menu),
            _ => unreachable!("window chrome message routed to matching handler"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::BootConfig;
    use crate::logic::i18n::Locale;
    use crate::storage::UserSettings;

    fn zh_app() -> RelayApp {
        let settings = UserSettings {
            locale: Locale::Zh,
            ..UserSettings::default()
        };
        let (app, _) = RelayApp::boot_with(BootConfig {
            storage_path: None,
            persist: false,
            settings_override: Some(settings),
            ..BootConfig::default()
        });
        app
    }

    #[test]
    fn context_and_window_title_track_nav_list_and_settings() {
        let mut app = zh_app();
        assert_eq!(app.window_title(), "全部 — Relay");
        assert_eq!(app.titlebar_context().0, "全部");

        let _ = app.update(Message::SelectNav(NavId::Today));
        assert_eq!(app.window_title(), "今天 — Relay");
        assert!(app.titlebar_context().1.is_some());

        let _ = app.update(Message::OpenSettings);
        assert_eq!(app.window_title(), "设置 — Relay");
        assert_eq!(app.titlebar_context().1, None);
    }

    #[test]
    fn window_controls_bypass_boot_and_close_failure_gates() {
        let mut app = zh_app();
        app.bootstrapped = false;
        assert!(app.gate_allows(&Message::WindowMinimize));
        assert!(app.gate_allows(&Message::WindowMinimize));
        assert!(app.gate_allows(&Message::WindowToggleMaximize));
        assert!(app.gate_allows(&Message::WindowTitlePressed));
        assert!(!app.gate_allows(&Message::ToggleSidebar));

        app.bootstrapped = true;
        app.close_flush_failed = Some("disk full".to_owned());
        let _ = app.update(Message::WindowMaximizedChanged(true));
        assert!(app.window_maximized());
        assert!(app.gate_allows(&Message::WindowResizeEdge(window::Direction::East)));
        assert!(app.gate_allows(&Message::CloseRequested));
    }

    #[test]
    fn titlebar_press_and_release_track_pointer_session() {
        let mut app = zh_app();
        app.bootstrapped = true;
        let _ = app.update(Message::WindowTitlePointerMoved(Point::new(100.0, 15.0)));
        let _ = app.update(Message::WindowTitlePressed);
        assert!(app.window_chrome_drag_pressing());
        let _ = app.update(Message::WindowTitlePointerMoved(Point::new(102.0, 16.0)));
        assert!(app.window_chrome_drag_pressing());
        let _ = app.update(Message::WindowTitleReleased);
        assert!(!app.window_chrome_drag_pressing());
    }
}
