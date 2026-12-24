use super::*;
use crate::theme::{self, Palette};
use crate::ui::controls::button::ButtonVariant;
use iced::widget::{button, checkbox, container, progress_bar, text_editor, text_input};
use iced::{Background, Color, Shadow, Theme};

pub(crate) fn button_style(
    p: Palette,
    variant: ButtonVariant,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    use button::Status;
    move |_, status| {
        let disabled = matches!(status, Status::Disabled);
        let hovered = matches!(status, Status::Hovered | Status::Pressed);
        let (background, text_color, border_color, border_width) = match variant {
            ButtonVariant::Default => {
                let bg = if hovered {
                    p.primary.scale_alpha(0.8)
                } else {
                    p.primary
                };
                (bg, p.primary_foreground, Color::TRANSPARENT, 1.0)
            }
            ButtonVariant::Outline => {
                let bg = if hovered { p.muted } else { p.background };
                (
                    bg,
                    p.foreground,
                    if p.dark { p.input } else { p.border },
                    1.0,
                )
            }
            ButtonVariant::Secondary => {
                let bg = if hovered {
                    crate::theme::mix(p.secondary, p.foreground, 0.05)
                } else {
                    p.secondary
                };
                (bg, p.secondary_foreground, Color::TRANSPARENT, 1.0)
            }
            ButtonVariant::Ghost => {
                // On light surfaces `muted` (ink-100) sits within 2/255 of the
                // canvas color, so ghost hover needs one step darker to read.
                let hover_bg = if p.dark { p.muted } else { p.ink.c200 };
                let bg = if hovered {
                    hover_bg
                } else {
                    Color::TRANSPARENT
                };
                (bg, p.foreground, Color::TRANSPARENT, 1.0)
            }
            ButtonVariant::Destructive => {
                let bg = if hovered {
                    p.destructive.scale_alpha(if p.dark { 0.3 } else { 0.2 })
                } else {
                    p.destructive.scale_alpha(if p.dark { 0.2 } else { 0.1 })
                };
                (bg, p.destructive, Color::TRANSPARENT, 1.0)
            }
            ButtonVariant::Link => (Color::TRANSPARENT, p.primary, Color::TRANSPARENT, 0.0),
        };
        let (background, text_color) = if disabled {
            (
                crate::theme::mix(background, p.background, 0.5),
                crate::theme::mix(text_color, p.background, 0.5),
            )
        } else {
            (background, text_color)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: border(border_color, border_width, 12.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(crate) fn input_style(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let (border_color, border_width) = match status {
            text_input::Status::Focused { .. } => (p.ink.c500, 1.0),
            text_input::Status::Hovered => (p.ink.c400, 1.0),
            text_input::Status::Active | text_input::Status::Disabled => (p.input, 1.0),
        };
        let background = if p.dark {
            crate::theme::mix(p.background, p.input, 0.3)
        } else {
            p.background
        };
        text_input::Style {
            background: Background::Color(background),
            border: border(border_color, border_width, 9.6),
            icon: p.muted_foreground,
            placeholder: p.muted_foreground,
            value: p.foreground,
            selection: p.selection,
        }
    }
}

pub(crate) fn editor_style(
    p: Palette,
) -> impl Fn(&Theme, text_editor::Status) -> text_editor::Style {
    move |_, status| {
        let border_color = match status {
            text_editor::Status::Focused { .. } => p.ink.c500,
            text_editor::Status::Hovered => p.ink.c400,
            text_editor::Status::Active | text_editor::Status::Disabled => p.input,
        };
        let background = if p.dark {
            crate::theme::mix(p.background, p.input, 0.3)
        } else {
            p.background
        };
        text_editor::Style {
            background: Background::Color(background),
            border: border(border_color, 1.0, 9.6),
            placeholder: p.muted_foreground,
            value: p.foreground,
            selection: p.selection,
        }
    }
}

pub(crate) fn checkbox_style(p: Palette) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_, status| {
        let (is_checked, hovered, disabled) = match status {
            checkbox::Status::Active { is_checked } => (is_checked, false, false),
            checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
            checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
        };
        let (background, border_color, icon_color) = if is_checked {
            let base_bg = p.primary;
            let base_border = p.primary;
            let base_icon = p.primary_foreground;
            if disabled {
                (
                    crate::theme::mix(base_bg, p.background, 0.5),
                    crate::theme::mix(base_border, p.background, 0.5),
                    crate::theme::mix(base_icon, p.background, 0.5),
                )
            } else {
                (base_bg, base_border, base_icon)
            }
        } else {
            let bg = if p.dark {
                crate::theme::mix(p.background, p.input, 0.3)
            } else {
                p.background
            };
            let border_color = if hovered { p.ink.c400 } else { p.input };
            (bg, border_color, p.primary_foreground)
        };
        checkbox::Style {
            background: Background::Color(background),
            icon_color,
            border: border(border_color, 1.0, 4.0),
            text_color: Some(if disabled {
                crate::theme::mix(p.foreground, p.background, 0.5)
            } else {
                p.foreground
            }),
        }
    }
}

pub(crate) fn progress_style(p: Palette) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(p.muted),
        bar: Background::Color(p.primary),
        border: border(p.muted, 0.0, 999.0),
    }
}

pub(crate) fn tooltip_container_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.ink.c900),
        background: Some(Background::Color(p.white)),
        border: border(p.ink.c250, 1.0, 9.0),
        shadow: theme::shadow::tooltip(),
        ..Default::default()
    }
}
