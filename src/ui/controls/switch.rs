//! Animated toggle switch (shadcn-style track with a sliding thumb).
//!
//! Drawn on a `Canvas` so the thumb position animates smoothly between states
//! via widget-owned `RedrawRequested` frames, matching `rotating_chevron`.

use iced::advanced::mouse;
use iced::widget::{canvas, mouse_area};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::logic::animation::{Curve, MotionValue, SWITCH_DURATION};
use crate::theme::{self, Palette};

const TRACK_WIDTH: f32 = 36.0;
const TRACK_HEIGHT: f32 = 20.0;
const THUMB_SIZE: f32 = 16.0;
const THUMB_INSET: f32 = 2.0;

struct SwitchMotion {
    value: MotionValue,
    initialized: bool,
}

impl Default for SwitchMotion {
    fn default() -> Self {
        Self {
            value: MotionValue::new(0.0),
            initialized: false,
        }
    }
}

struct SwitchProgram {
    checked: bool,
    palette: Palette,
}

impl<Message> canvas::Program<Message> for SwitchProgram {
    type State = SwitchMotion;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            if !state.initialized {
                state.value = MotionValue::new(if self.checked { 1.0 } else { 0.0 });
                state.initialized = true;
            }
            state.value.advance_with_curves(
                self.checked,
                SWITCH_DURATION,
                SWITCH_DURATION,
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
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let p = self.palette;
        let progress = if state.initialized {
            state.value.value
        } else if self.checked {
            1.0
        } else {
            0.0
        };
        let hovered = cursor.is_over(bounds);
        let track_color = if self.checked {
            if hovered {
                theme::mix(p.primary, p.background, 0.14)
            } else {
                p.primary
            }
        } else if hovered {
            theme::mix(p.input, p.foreground, 0.14)
        } else {
            p.input
        };
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let track = canvas::Path::rounded_rectangle(
            Point::ORIGIN,
            Size::new(TRACK_WIDTH, TRACK_HEIGHT),
            (TRACK_HEIGHT / 2.0).into(),
        );
        frame.fill(&track, track_color);
        let travel = TRACK_WIDTH - THUMB_SIZE - THUMB_INSET * 2.0;
        let thumb_x = THUMB_INSET + progress.clamp(0.0, 1.0) * travel;
        let thumb = canvas::Path::rounded_rectangle(
            Point::new(thumb_x, THUMB_INSET),
            Size::new(THUMB_SIZE, THUMB_SIZE),
            (THUMB_SIZE / 2.0).into(),
        );
        frame.fill(&thumb, p.background);
        vec![frame.into_geometry()]
    }
}

pub fn switch<'a, Message: Clone + 'a>(
    checked: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    let canvas = canvas::Canvas::new(SwitchProgram {
        checked,
        palette: *p,
    })
    .width(Length::Fixed(TRACK_WIDTH))
    .height(Length::Fixed(TRACK_HEIGHT));
    mouse_area(canvas)
        .on_press(on_toggle(!checked))
        .interaction(mouse::Interaction::Pointer)
        .into()
}
