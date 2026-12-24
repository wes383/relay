use crate::logic::animation::{Curve, OVERLAY_DURATION, progress};
use iced::widget::{container, mouse_area, opaque, space};
use iced::{Element, Length};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub(in crate::ui::overlay::anchored) struct MotionState {
    pub(super) value: f32,
    pub(super) from: f32,
    pub(super) target: f32,
    pub(super) duration: Duration,
    pub(super) started: Option<Instant>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            value: 0.0,
            from: 0.0,
            target: 0.0,
            duration: OVERLAY_DURATION,
            started: None,
        }
    }
}

impl MotionState {
    pub(super) fn advance(
        &mut self,
        open: bool,
        open_duration: Duration,
        close_duration: Duration,
        now: Instant,
    ) {
        if let Some(started) = self.started {
            let t = progress(now.saturating_duration_since(started), self.duration);
            if t >= 1.0 {
                self.value = self.target;
                self.started = None;
            } else {
                let eased = Curve::Overlay.evaluate(t);
                self.value = self.from + (self.target - self.from) * eased;
            }
        }
        let target = if open { 1.0 } else { 0.0 };
        if (self.target - target).abs() > 1.0e-4 {
            self.from = self.value;
            self.target = target;
            self.duration = if open { open_duration } else { close_duration };
            if (self.from - target).abs() < 1.0e-3 {
                self.value = target;
                self.started = None;
            } else {
                self.started = Some(now);
            }
        }
    }
}

pub(in crate::ui::overlay::anchored) fn make_backdrop<'a, Message: Clone + 'a>(
    on_dismiss: Option<Message>,
) -> Element<'a, Message> {
    let surface = container(space()).width(Length::Fill).height(Length::Fill);
    let area = mouse_area(surface);
    match on_dismiss {
        Some(message) => area.on_press(message).into(),
        None => opaque(area),
    }
}
