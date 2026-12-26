//! Animated `ChevronDown` vector widget.
//!
//! Draws the Lucide chevron stroke on a `Canvas` frame rotated around its center
//! with `Frame::rotate`, so intermediate angles never re-parse SVG handles or
//! re-shape text. Motion advances only on `RedrawRequested` and continues via
//! `Action::request_redraw()`.

use iced::advanced::mouse;
use iced::widget::canvas;
use iced::{Color, Element, Event, Length, Point, Rectangle, Renderer, Theme, Vector};

use crate::logic::animation::{CHEVRON_DURATION, ChevronRotation, Curve, MotionValue};

struct ChevronMotion {
    value: MotionValue,
    initialized: bool,
}

impl Default for ChevronMotion {
    fn default() -> Self {
        Self {
            value: MotionValue::new(0.0),
            initialized: false,
        }
    }
}

struct ChevronProgram {
    size: f32,
    color: Color,
    stroke_width: f32,
    open: bool,
    rotation: ChevronRotation,
}

impl<Message> canvas::Program<Message> for ChevronProgram {
    type State = ChevronMotion;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            if !state.initialized {
                state.value = MotionValue::new(if self.open { 1.0 } else { 0.0 });
                state.initialized = true;
            }
            state.value.advance_with_curves(
                self.open,
                CHEVRON_DURATION,
                CHEVRON_DURATION,
                Curve::Chevron,
                Curve::Chevron,
                *now,
            );
            if state.value.is_animating() {
                return Some(canvas::Action::request_redraw());
            }
        }
        None
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let open_progress = if state.initialized {
            state.value.value
        } else if self.open {
            1.0
        } else {
            0.0
        };
        let angle = self.rotation.angle(open_progress);

        let unit = self.size / 24.0;
        // Lucide chevron-down path `m6 9 6 6 6-6` shifted to center (12, 12).
        let path = canvas::Path::new(|builder| {
            builder.move_to(Point::new(-6.0 * unit, -3.0 * unit));
            builder.line_to(Point::new(0.0, 3.0 * unit));
            builder.line_to(Point::new(6.0 * unit, -3.0 * unit));
        });
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        frame.translate(Vector::new(center.x, center.y));
        frame.rotate(angle);
        frame.stroke(
            &path,
            canvas::Stroke {
                style: canvas::Style::Solid(self.color),
                width: self.stroke_width * unit,
                line_cap: canvas::LineCap::Round,
                line_join: canvas::LineJoin::Round,
                ..Default::default()
            },
        );
        vec![frame.into_geometry()]
    }
}

pub(crate) fn rotating_chevron<'a, Message: 'a>(
    size: f32,
    color: Color,
    stroke_width: f32,
    open: bool,
    rotation: ChevronRotation,
) -> Element<'a, Message> {
    canvas::Canvas::new(ChevronProgram {
        size,
        color,
        stroke_width,
        open,
        rotation,
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
}
