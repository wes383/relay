use crate::logic::animation::MotionValue;
use iced::advanced::mouse;
use iced::{Element, Point, Rectangle};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub(in crate::ui::overlay) struct MotionState {
    pub(in crate::ui::overlay) progress: MotionValue,
    /// Set by overlay layout and persisted in the widget tree so draw-time
    /// overlay instances (rebuilt every draw by Iced) see the real flip side.
    pub(in crate::ui::overlay) above: bool,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            progress: MotionValue::new(0.0),
            above: false,
        }
    }
}

impl MotionState {
    pub(in crate::ui::overlay) fn value(&self) -> f32 {
        self.progress.value
    }

    pub(in crate::ui::overlay) fn advance(
        &mut self,
        open: bool,
        open_duration: Duration,
        close_duration: Duration,
        now: Instant,
    ) {
        self.progress
            .advance(open, open_duration, close_duration, now);
    }
}

pub(crate) fn make_backdrop<'a, Message: Clone + 'a>(
    on_dismiss: Option<Message>,
) -> Element<'a, Message> {
    use iced::Length;
    use iced::widget::{container, mouse_area, opaque, space};

    let surface = container(space()).width(Length::Fill).height(Length::Fill);
    let area = mouse_area(surface);
    match on_dismiss {
        Some(message) => area.on_press(message).into(),
        None => opaque(area),
    }
}

/// Converts a window-space cursor into the unshifted layout space of content
/// that is drawn translated down by `visual_offset_y` pixels.
pub(crate) fn cursor_in_layout_space(cursor: mouse::Cursor, visual_offset_y: f32) -> mouse::Cursor {
    if visual_offset_y.abs() < 1.0e-3 {
        return cursor;
    }
    match cursor.position() {
        Some(position) => {
            mouse::Cursor::Available(Point::new(position.x, position.y - visual_offset_y))
        }
        None => cursor,
    }
}

/// Returns `rect` translated by `visual_offset_y` (matching `draw` translation).
pub(crate) fn shifted_rect_y(rect: Rectangle, visual_offset_y: f32) -> Rectangle {
    Rectangle {
        y: rect.y + visual_offset_y,
        ..rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_and_bounds_agree_with_draw_translation() {
        let layout_bounds = Rectangle {
            x: 100.0,
            y: 200.0,
            width: 200.0,
            height: 100.0,
        };
        let slide_y = -8.0;
        let visual_top = 192.0;
        let visual_cursor = mouse::Cursor::Available(Point::new(110.0, visual_top + 2.0));
        let local_cursor = cursor_in_layout_space(visual_cursor, slide_y);
        assert_eq!(local_cursor.position(), Some(Point::new(110.0, 202.0)));
        assert!(local_cursor.is_over(layout_bounds));
        let shifted = shifted_rect_y(layout_bounds, slide_y);
        assert!(shifted.contains(Point::new(110.0, visual_top + 2.0)));
        assert!(!layout_bounds.contains(Point::new(110.0, visual_top + 2.0)));
    }
}
