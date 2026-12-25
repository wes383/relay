//! Style closures for the date/time picker controls.

use iced::widget::button;
use iced::{Background, Border, Color, Shadow, Theme};

use crate::theme::{self, Palette, RADIUS};

fn pressed_or_hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

pub(super) fn field_trigger_style(
    p: Palette,
    open: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status);
        let background = if p.dark {
            theme::mix(p.background, p.input, 0.3)
        } else {
            p.background
        };
        let border_color = if open {
            theme::scale_alpha(p.ink.c950, 0.35)
        } else if hovered {
            p.ink.c300
        } else {
            p.ink.c250
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: p.ink.c950,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn time_trigger_style(
    p: Palette,
    open: bool,
    enabled: bool,
    compact: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status) && enabled;
        let background = if p.dark {
            theme::mix(p.background, p.input, 0.3)
        } else {
            p.background
        };
        let border_color = if !enabled {
            theme::scale_alpha(p.ink.c250, 0.45)
        } else if open {
            theme::scale_alpha(p.ink.c950, 0.35)
        } else if hovered {
            p.ink.c300
        } else {
            p.ink.c250
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: p.ink.c950,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: if compact { 8.0 } else { 9.0 }.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn time_option_button_style(
    p: Palette,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status) && !selected;
        let background = if selected {
            p.ink.c950
        } else if hovered {
            p.ink.c100
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected { p.background } else { p.ink.c900 },
            border: Border::default().rounded(7.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn date_panel_style(p: Palette) -> impl Fn(&Theme) -> iced::widget::container::Style {
    move |_| iced::widget::container::Style {
        text_color: Some(p.popover_foreground),
        background: Some(Background::Color(p.popover)),
        border: Border {
            color: p.ink.c200,
            width: 1.0,
            radius: RADIUS.into(),
        },
        shadow: crate::theme::shadow::fade(crate::theme::shadow::date_panel(p.dark), p.fade),
        ..Default::default()
    }
}

pub(super) fn ghost_icon_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status);
        let background = if hovered {
            Some(Background::Color(p.ink.c100))
        } else {
            Some(Background::Color(Color::TRANSPARENT))
        };
        button::Style {
            background,
            text_color: p.ink.c700,
            border: Border::default().rounded(8.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn quick_button_style(
    p: Palette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status);
        let (background, border_color, text_color) = if active {
            (p.ink.c950, p.ink.c950, p.background)
        } else if hovered {
            (p.ink.c100, p.ink.c250, p.ink.c950)
        } else {
            (p.popover, p.ink.c250, p.ink.c800)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 7.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn clear_button_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status);
        let disabled = status == button::Status::Disabled;
        let text_color = if disabled {
            theme::scale_alpha(p.ink.c700, 0.4)
        } else if hovered {
            p.ink.c950
        } else {
            p.ink.c700
        };
        let background = if hovered && !disabled {
            p.ink.c100
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border::default().rounded(7.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn day_text_color(p: Palette, selected: bool, outside: bool, disabled: bool) -> Color {
    if selected {
        p.background
    } else if disabled {
        theme::scale_alpha(p.muted_foreground, 0.5)
    } else if outside {
        p.muted_foreground
    } else {
        p.ink.c900
    }
}

pub(super) fn day_button_style(
    p: Palette,
    selected: bool,
    today: bool,
    disabled: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status) && !disabled && !selected;
        let background = if selected {
            p.ink.c950
        } else if hovered || today {
            p.ink.c100
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: day_text_color(p, selected, false, disabled),
            border: Border::default().rounded(9.6),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn time_clear_button_style(
    p: Palette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = pressed_or_hovered(status);
        button::Style {
            background: hovered.then_some(Background::Color(p.ink.c150)),
            text_color: if hovered { p.ink.c900 } else { p.ink.c700 },
            border: Border::default().rounded(5.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}
