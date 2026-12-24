//! Priority badge, soft colors, and dot helpers shared by inspector surfaces.

use iced::font::Weight;
use iced::widget::{container, text};
use iced::{Background, Border, Color, Element, Padding};

use crate::app::Message;
use crate::logic::workspace_data::TaskPriority;
use crate::theme::{self, Palette};

pub(super) fn priority_badge<'a>(
    label: &'a str,
    priority: TaskPriority,
    p: &Palette,
) -> Element<'a, Message> {
    let (background, foreground) = priority_badge_colors(priority, p);
    container(
        text(label)
            .size(10.5)
            .font(theme::font(Weight::Medium))
            .color(foreground),
    )
    .padding(Padding {
        top: 2.0,
        bottom: 2.0,
        left: 8.0,
        right: 8.0,
    })
    .style(move |_| container::Style {
        background: Some(Background::Color(background)),
        border: Border::default().rounded(5.0),
        ..Default::default()
    })
    .into()
}

pub(super) fn priority_badge_colors(priority: TaskPriority, p: &Palette) -> (Color, Color) {
    match priority {
        TaskPriority::P1 => (p.p1_soft, p.destructive),
        TaskPriority::P2 => (p.p2_soft, p.p2_strong),
        TaskPriority::P3 => (p.p3_soft, p.p3_strong),
        TaskPriority::P4 => (p.ink.c100, p.ink.c800),
    }
}

pub(super) fn priority_dot(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}
