use crate::app::{Message, RelayApp, frames};
use crate::logic::calendar::{CalendarDropTarget, CalendarMode};
use crate::logic::layout::{self, LayoutTier};
use crate::logic::workspace_data::ViewMode;
use crate::logic::workspace_view;
use crate::theme::{self, ResolvedTheme, resolve_theme};
use crate::ui::workspace;
use iced::{Element, Size, Subscription, system, window};
use std::time::Duration;

impl RelayApp {
    pub fn view(&self) -> Element<'_, Message> {
        let p = theme::palette(self.is_dark());
        let body = if let Some(gate) = workspace::boot_gate_layer(self, &p) {
            gate
        } else {
            workspace::view(self)
        };
        workspace::window_shell_view(self, &p, body)
    }

    /// Multi-window daemon view: the small quick-capture window renders its own
    /// compact panel; every other window renders the main workspace.
    pub fn view_for_window(&self, window: window::Id) -> Element<'_, Message> {
        if self.is_quick_capture_window(window) {
            let p = theme::palette(self.is_dark());
            workspace::quick_capture_window_view(self, &p)
        } else {
            self.view()
        }
    }

    pub fn window_title_for(&self, window: window::Id) -> String {
        if self.is_quick_capture_window(window) {
            crate::strings::messages(self.settings.locale)
                .quick_add
                .window_title
                .to_owned()
        } else {
            self.window_title()
        }
    }

    pub fn theme_for_window(&self, window: window::Id) -> iced::Theme {
        if self.is_quick_capture_window(window) {
            crate::theme::transparent_theme(self.is_dark())
        } else {
            self.theme()
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            system::theme_changes().map(Message::SystemTheme),
            window::resize_events().map(|(id, size)| Message::MainWindowResized(id, size)),
            window::close_events().map(Message::WindowClosed),
            crate::app::window_chrome::subscription(self.window_chrome_drag_pressing()),
        ];
        subscriptions.push(frames::subscription());
        // Save debounce and toast expiry are deadline checks, not motion.
        // Poll them at a low fixed cadence instead of holding the vsync frame
        // loop open for the whole toast lifetime or debounce window.
        if self.persistence.needs_polling() || self.toasts.has_pending_expiry() {
            subscriptions
                .push(iced::time::every(Duration::from_millis(250)).map(|_| Message::FrameTick));
        }
        if self.any_drag_session_active() {
            subscriptions.push(iced::event::listen_with(
                crate::app::drag_session::pointer_event,
            ));
        }
        let list_id = self.active_list_id.as_deref();
        if workspace_view::effective_view_mode_for(self.active_nav, list_id, self.view_mode)
            == ViewMode::Calendar
            && self.active_calendar_mode(workspace_view::is_today_view(self.active_nav, list_id))
                != CalendarMode::Month
        {
            subscriptions
                .push(iced::time::every(Duration::from_secs(60)).map(|_| Message::CalendarNowTick));
        }
        subscriptions.push(iced::event::listen_with(
            crate::app::shortcuts::shortcut_event,
        ));
        if self.boot_config.system_integration {
            subscriptions.push(self.tray_subscription());
            subscriptions.push(self.quick_capture_subscription());
        }
        subscriptions.push(iced::event::listen_with(
            crate::app::quick_capture::focus_event,
        ));
        subscriptions.push(iced::event::listen_with(crate::app::today::window_event));
        subscriptions.push(iced::time::every(self.midnight_delay).map(|_| Message::TodayTimer));
        subscriptions.push(crate::notifications::activation_subscription());
        if let Some(interval) = self.reminder_tick_interval() {
            subscriptions.push(iced::time::every(interval).map(|_| Message::ReminderTimer));
        }
        if self.inspector.subtask_adding
            || self.inspector.title_draft.is_some()
            || self.inspector.description_draft.is_some()
        {
            subscriptions.push(iced::event::listen_with(
                crate::app::shortcuts::inspector_blur_event,
            ));
        }
        Subscription::batch(subscriptions)
    }

    pub fn theme(&self) -> iced::Theme {
        theme::theme(self.is_dark())
    }

    pub fn window_size() -> Size {
        Size::new(1280.0, 720.0)
    }

    pub fn window_title(&self) -> String {
        self.window_title_text()
    }

    pub fn is_dark(&self) -> bool {
        resolve_theme(
            self.settings.theme,
            self.system_mode == iced::theme::Mode::Dark,
        ) == ResolvedTheme::Dark
    }

    pub fn window_width(&self) -> f32 {
        self.window_width
    }

    pub fn window_height(&self) -> f32 {
        self.window_height
    }

    pub fn calendar_day(&self) -> Option<&str> {
        self.calendar_day.as_deref()
    }

    pub fn calendar_unscheduled_open(&self) -> bool {
        self.calendar_unscheduled_open
    }

    pub fn calendar_hovered_task(&self) -> Option<&str> {
        self.calendar_hovered_task.as_deref()
    }

    pub fn calendar_drag_active(&self) -> bool {
        self.calendar_drag
            .as_ref()
            .is_some_and(|drag| drag.dragging)
    }

    pub fn calendar_dragging_task_id(&self) -> Option<&str> {
        self.calendar_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .map(|drag| drag.task_id.as_str())
    }

    pub fn calendar_drag_preview(&self) -> Option<(&str, iced::Point, iced::Point, f32)> {
        let drag = self.calendar_drag.as_ref().filter(|drag| drag.dragging)?;
        Some((
            drag.task_id.as_str(),
            drag.cursor,
            drag.offset,
            drag.source_width,
        ))
    }

    pub fn calendar_drop_target(&self) -> Option<&CalendarDropTarget> {
        self.calendar_drag
            .as_ref()
            .filter(|drag| drag.dragging)
            .and_then(|drag| drag.drop_target.as_ref())
    }

    pub fn tier(&self) -> LayoutTier {
        layout::layout_tier(self.window_width)
    }
}
