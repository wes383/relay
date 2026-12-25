//! Shared style closures for modal overlays and sheets.

use iced::border::Border;
use iced::widget::container;
use iced::{Background, Shadow, Theme};

use crate::theme::{self, Palette, RADIUS_LG, RADIUS_MD, RADIUS_XL};

pub(crate) fn card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: theme::scale_alpha(p.foreground, 0.10),
            width: 1.0,
            radius: RADIUS_XL.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub(crate) fn sheet_panel_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: theme::shadow::sheet_panel(p.dark),
        ..Default::default()
    }
}

pub(crate) fn divider_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.border)),
        ..Default::default()
    }
}

fn floating_panel(p: Palette, radius: f32) -> container::Style {
    container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: theme::scale_alpha(p.foreground, 0.10),
            width: 1.0,
            radius: radius.into(),
        },
        shadow: theme::shadow::fade(theme::shadow::floating_panel(p.dark), p.fade),
        ..Default::default()
    }
}

pub(crate) fn popover_panel_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| floating_panel(p, RADIUS_MD)
}

pub(crate) fn menu_panel_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| floating_panel(p, RADIUS_LG)
}
