//! Tooltip wrapper with palette-driven container style.

use std::time::Duration;

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::tooltip::{Position, Tooltip};
use iced::widget::{container, row, text};
use iced::{Background, Border, Element, Length, Padding};

use super::style::tooltip_container_style;
use crate::theme::{self, Palette};

const TOOLTIP_DELAY: Duration = Duration::from_millis(350);

pub fn tooltip<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    label: &'a str,
    position: Position,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let label = text(label)
        .size(11.0)
        .font(theme::font(Weight::Medium))
        .color(p.ink.c900);
    let tip = container(label).padding(Padding {
        top: 0.0,
        right: 4.0,
        bottom: 0.0,
        left: 4.0,
    });
    Tooltip::new(content, tip, position)
        .delay(TOOLTIP_DELAY)
        .gap(8)
        .padding(6.0)
        .style(move |theme| tooltip_container_style(palette)(theme))
        .into()
}

/// Button tooltip that waits briefly before opening and renders optional
/// shortcut keys as small Kbd pills next to the label. The shared Tooltip
/// widget hides on click and stays suppressed until the pointer leaves.
pub fn tooltip_with_shortcut<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    label: &'a str,
    shortcut: Option<&'a str>,
    position: Position,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let label = text(label)
        .size(11.0)
        .font(theme::font(Weight::Medium))
        .color(p.ink.c900);
    let tip: Element<'a, Message> = match shortcut {
        None => label.into(),
        Some(shortcut) => {
            let keys: Vec<Element<'a, Message>> = shortcut
                .split_whitespace()
                .map(|key| shortcut_kbd(key, &palette))
                .collect();
            row![label, row(keys).spacing(4.0).align_y(Vertical::Center)]
                .spacing(6.0)
                .align_y(Vertical::Center)
                .into()
        }
    };
    let tip = container(tip).padding(Padding {
        top: 0.0,
        right: 4.0,
        bottom: 0.0,
        left: 4.0,
    });
    Tooltip::new(content, tip, position)
        .delay(TOOLTIP_DELAY)
        .gap(8)
        .padding(6.0)
        .style(move |theme| tooltip_container_style(palette)(theme))
        .into()
}

fn shortcut_kbd<'a, Message: 'a>(key: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let single = key.chars().count() <= 1;
    let mut pill = container(
        text(key)
            .size(9.0)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700),
    )
    .height(Length::Fixed(18.0))
    .padding(Padding::from([0, 6]))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center);
    if single {
        pill = pill.width(Length::Fixed(19.0));
    }
    pill.style(move |_| container::Style {
        background: Some(Background::Color(palette.ink.c100)),
        border: Border::default()
            .color(palette.ink.c250)
            .width(1.0)
            .rounded(6.0),
        ..Default::default()
    })
    .into()
}
