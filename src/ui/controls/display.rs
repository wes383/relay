//! Small presentational controls: Badge, Avatar, Kbd.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{container, text};
use iced::{Background, Element, Length, Padding};

use super::style::{badge_background, badge_border_color, badge_text_color, border};
use crate::theme::{self, FONT_SM, FONT_XS, Palette, RADIUS_KBD, RADIUS_PILL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Destructive,
    Outline,
}

pub fn badge<'a, Message: 'a>(
    label: &'a str,
    variant: BadgeVariant,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let text_color = badge_text_color(palette, variant);
    container(
        text(label)
            .size(FONT_XS)
            .font(theme::font(Weight::Medium))
            .color(text_color),
    )
    .padding(Padding::from([3, 8]))
    .style(move |_| container::Style {
        text_color: Some(text_color),
        background: Some(badge_background(palette, variant)),
        border: border(badge_border_color(palette, variant), 1.0, RADIUS_PILL),
        ..Default::default()
    })
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarSize {
    Sm,
    Md,
    Lg,
}

impl AvatarSize {
    const fn px(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Md => 32.0,
            Self::Lg => 40.0,
        }
    }
}

pub fn avatar<'a, Message: 'a>(
    initials: &'a str,
    size: AvatarSize,
    p: &Palette,
) -> Element<'a, Message> {
    let px = size.px();
    let text_color = p.secondary_foreground;
    let palette = *p;
    container(
        text(initials)
            .size(if px <= 24.0 { FONT_XS } else { FONT_SM })
            .font(theme::font(Weight::Medium))
            .color(text_color),
    )
    .width(Length::Fixed(px))
    .height(Length::Fixed(px))
    .center_x(Length::Fixed(px))
    .center_y(Length::Fixed(px))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(move |_| container::Style {
        text_color: Some(text_color),
        background: Some(Background::Color(palette.secondary)),
        border: border(palette.border, 1.0, RADIUS_PILL),
        ..Default::default()
    })
    .into()
}

pub fn kbd<'a, Message: 'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(
        text(label)
            .size(11.0)
            .font(theme::font(Weight::Medium))
            .color(p.muted_foreground),
    )
    .padding(Padding::from([2, 6]))
    .style(move |_| container::Style {
        text_color: Some(palette.muted_foreground),
        background: Some(Background::Color(palette.muted)),
        border: border(palette.border, 1.0, RADIUS_KBD),
        ..Default::default()
    })
    .into()
}
