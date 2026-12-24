//! Backdrop and centered layer primitives shared by all modal overlays.

use iced::widget::{center, container, mouse_area, opaque, space, stack};
use iced::{Background, Element, Length, Padding, Vector};

use crate::logic::animation::OVERLAY_SLIDE;
use crate::theme::Palette;
use crate::ui::controls::{IgnoreInput, Motion};

/// Full-size clickable backdrop painted above the page and below dialog content.
pub fn backdrop<'a, Message: Clone + 'a>(
    on_press: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    backdrop_with_opacity(on_press, p, 1.0)
}

/// Backdrop with an animated alpha multiplier for sheet enter/exit transitions.
pub fn backdrop_with_opacity<'a, Message: Clone + 'a>(
    on_press: Option<Message>,
    p: &Palette,
    opacity: f32,
) -> Element<'a, Message> {
    let mut color = p.backdrop;
    color.a *= opacity.clamp(0.0, 1.0);
    let surface = container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..Default::default()
        });
    let area = mouse_area(surface);
    match on_press {
        Some(message) => area.on_press(message).into(),
        None => area.into(),
    }
}

/// Places `content` in the middle of the viewport, above a backdrop.
///
/// `motion` drives the short slide transition and backdrop fade; `inert`
/// makes the whole layer ignore input while it animates out. The content is
/// wrapped in `opaque` so clicks inside it never reach the backdrop.
pub fn center_layer<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    backdrop_press: Option<Message>,
    p: &Palette,
    motion: f32,
    inert: bool,
) -> Element<'a, Message> {
    let progress = motion.clamp(0.0, 1.0);
    let content: Element<'a, Message> = Motion::new(
        opaque(content),
        Vector::new(0.0, (1.0 - progress) * OVERLAY_SLIDE),
    )
    .into();
    let layer = stack![
        backdrop_with_opacity(if inert { None } else { backdrop_press }, p, progress),
        center(container(content).padding(Padding::from([16, 16])))
    ]
    .width(Length::Fill)
    .height(Length::Fill);
    if inert {
        IgnoreInput::new(layer).into()
    } else {
        layer.into()
    }
}
