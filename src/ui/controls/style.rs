//! Shared widget style closures referencing palette tokens.

use iced::border::Border;

use iced::{Background, Color};

use super::display::BadgeVariant;

use crate::theme::Palette;

mod widgets;

pub(crate) use self::widgets::button_style;

pub(crate) use self::widgets::input_style;

pub(crate) use self::widgets::editor_style;

pub(crate) use self::widgets::checkbox_style;

pub(crate) use self::widgets::progress_style;

pub(crate) use self::widgets::tooltip_container_style;

mod scroll;

pub(crate) use self::scroll::scrollbar;

pub(crate) use self::scroll::menu_scrollbar;

pub(crate) use self::scroll::PAGE_SCROLLBAR_GUTTER;

pub(crate) use self::scroll::page_scrollbar;

pub(crate) use self::scroll::scrollable_style;

pub(crate) use self::scroll::scrollable_style_with_visibility;

pub(crate) fn border(color: Color, width: f32, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

pub(crate) fn badge_background(p: Palette, variant: BadgeVariant) -> Background {
    let color = match variant {
        BadgeVariant::Default => p.primary,
        BadgeVariant::Secondary => p.secondary,
        BadgeVariant::Destructive => p.destructive.scale_alpha(if p.dark { 0.2 } else { 0.1 }),
        BadgeVariant::Outline => Color::TRANSPARENT,
    };
    Background::Color(color)
}

pub(crate) fn badge_text_color(p: Palette, variant: BadgeVariant) -> Color {
    match variant {
        BadgeVariant::Default => p.primary_foreground,
        BadgeVariant::Secondary => p.secondary_foreground,
        BadgeVariant::Destructive => p.destructive,
        BadgeVariant::Outline => p.foreground,
    }
}

pub(crate) fn badge_border_color(p: Palette, variant: BadgeVariant) -> Color {
    match variant {
        BadgeVariant::Outline => p.border,
        _ => Color::TRANSPARENT,
    }
}
