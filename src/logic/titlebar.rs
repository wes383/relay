//! Pure layout thresholds, context labels, and drag/double-click disambiguation for the custom title bar.

use super::drag::DRAG_THRESHOLD_SQ;
use super::i18n::Locale;
use super::workspace_data::{NavId, nav_label};

pub const TITLEBAR_HEIGHT: f32 = 38.0;
pub const SEARCH_PILL_WIDTH: f32 = 280.0;
pub const RESIZE_EDGE_PX: f32 = 4.0;
pub const RESIZE_CORNER_PX: f32 = 12.0;

/// Below `COMPACT_MIN_WIDTH` the narrow top bar already renders its own search entry.
pub fn shows_wide_search(window_width: f32) -> bool {
    window_width >= super::layout::COMPACT_MIN_WIDTH
}

pub fn context_label<'a>(
    settings_open: bool,
    settings_title: &'static str,
    list_name: Option<&'a str>,
    nav: NavId,
    locale: Locale,
) -> &'a str {
    if settings_open {
        settings_title
    } else if let Some(name) = list_name {
        name
    } else {
        nav_label(nav, locale)
    }
}

pub fn window_title_for(context: &str, app_name: &str) -> String {
    if context.is_empty() || context == app_name {
        app_name.to_owned()
    } else {
        format!("{context} — {app_name}")
    }
}

/// Separates title-bar window dragging from double-click maximize by requiring a
/// pointer movement past the shared drag threshold before starting an OS drag loop.
#[derive(Debug, Default, Clone, Copy)]
pub struct TitlebarDragTracker {
    pressed: bool,
    origin: Option<(f32, f32)>,
    drag_started: bool,
}

impl TitlebarDragTracker {
    pub fn press(&mut self, origin: Option<(f32, f32)>) {
        self.pressed = true;
        self.origin = origin;
        self.drag_started = false;
    }

    pub fn move_to(&mut self, point: (f32, f32)) -> bool {
        if !self.pressed || self.drag_started {
            return false;
        }
        let Some((ox, oy)) = self.origin else {
            self.origin = Some(point);
            return false;
        };
        let dx = point.0 - ox;
        let dy = point.1 - oy;
        if dx * dx + dy * dy >= DRAG_THRESHOLD_SQ {
            self.origin = None;
            self.drag_started = true;
            return true;
        }
        false
    }

    pub fn release(&mut self) {
        self.pressed = false;
        self.origin = None;
        self.drag_started = false;
    }

    pub fn double_click(&mut self) -> bool {
        let toggle = !self.drag_started;
        self.release();
        toggle
    }

    pub fn is_pressing(&self) -> bool {
        self.pressed
    }
}
