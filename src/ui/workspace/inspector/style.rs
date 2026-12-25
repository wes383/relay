//! Shared styles for inspector rows, popovers, and compact editors.

use iced::font::Weight;
use iced::widget::{button as iced_button, container, text};
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::app::Message;
use crate::logic::i18n::Locale;
use crate::theme::{self, Palette};
use crate::ui::overlay::{AnchorAlign, PopoverOptions};
use crate::ui::workspace::date_picker::date_time_panel_width;

pub(super) const POPOVER_WIDTH: f32 = 236.0;
pub(super) const POPOVER_MAX_HEIGHT: f32 = 420.0;

pub(super) fn inspector_popover_options() -> PopoverOptions {
    PopoverOptions {
        width: POPOVER_WIDTH,
        padding: Padding::from([6, 6]),
        max_height: Some(POPOVER_MAX_HEIGHT),
        scrollable: true,
    }
}

pub(super) fn date_time_popover_options(locale: Locale) -> PopoverOptions {
    PopoverOptions {
        width: date_time_panel_width(locale),
        padding: Padding {
            top: 4.0,
            bottom: 4.0,
            left: 0.0,
            right: 0.0,
        },
        max_height: Some(POPOVER_MAX_HEIGHT),
        scrollable: true,
    }
}

/// Footer inset for date/time popovers. The panel adds 4 px below its
/// content, so a 4 px footer bottom matches the 8 px left/right inset.
pub(super) const POPOVER_FOOTER_PADDING: Padding = Padding {
    top: 8.0,
    bottom: 4.0,
    left: 8.0,
    right: 8.0,
};

pub(super) fn popover_align() -> AnchorAlign {
    AnchorAlign::Start
}

pub(super) fn divider<'a>(color: Color) -> Element<'a, Message> {
    container(iced::widget::space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..Default::default()
        })
        .into()
}

pub(super) fn subtle_button<'a>(
    label: impl Into<String>,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_button(
        container(
            text(label.into())
                .size(11.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        )
        .center_y(Length::Fill),
    )
    .height(Length::Fixed(26.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 6.0,
        right: 6.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: hovered.then_some(Background::Color(palette.ink.c150)),
            text_color: if hovered {
                palette.ink.c900
            } else {
                palette.ink.c700
            },
            border: Border::default().rounded(6.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(on_press)
    .into()
}

pub(super) fn primary_button<'a>(
    label: &'a str,
    enabled: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let text_color = if enabled {
        palette.background
    } else {
        theme::scale_alpha(palette.background, 0.75)
    };
    let mut widget = iced_button(
        container(
            text(label)
                .size(11.5)
                .font(theme::font(Weight::Medium))
                .color(text_color),
        )
        .center_y(Length::Fill),
    )
    .height(Length::Fixed(28.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 12.0,
        right: 12.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        let background = if enabled {
            if hovered {
                palette.ink.c900
            } else {
                palette.ink.c950
            }
        } else {
            theme::mix(palette.ink.c950, palette.background, 0.6)
        };
        iced::widget::button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border::default().rounded(8.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    });
    if enabled {
        widget = widget.on_press(on_press);
    }
    widget.into()
}

pub(super) fn ghost_icon_button<'a>(
    glyph: Element<'a, Message>,
    size: f32,
    radius: f32,
    on_press: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut widget = iced_button(container(glyph).center(Length::Fill))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .padding(0)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c150)),
                text_color: palette.ink.c900,
                border: Border::default().rounded(radius),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        });
    if let Some(message) = on_press {
        widget = widget.on_press(message);
    }
    widget.into()
}

pub(super) fn option_button<'a>(
    content: impl Into<Element<'a, Message>>,
    selected_background: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let body = container(content.into()).width(Length::Fill);
    iced_button(body)
        .width(Length::Fill)
        .height(Length::Shrink)
        .padding(Padding {
            top: 6.0,
            bottom: 6.0,
            left: 8.0,
            right: 8.0,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            let background = if selected_background {
                palette.ink.c950
            } else if hovered {
                palette.ink.c150
            } else {
                Color::TRANSPARENT
            };
            iced::widget::button::Style {
                background: Some(Background::Color(background)),
                text_color: if selected_background {
                    palette.background
                } else {
                    palette.ink.c900
                },
                border: Border::default().rounded(7.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .on_press(on_press)
        .into()
}

pub(super) fn segmented_button<'a>(
    label: &'a str,
    selected: bool,
    height: f32,
    font_size: f32,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let text_color = if selected {
        palette.background
    } else {
        palette.ink.c700
    };
    iced_button(
        container(
            text(label)
                .size(font_size)
                .font(theme::font(if selected {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(text_color),
        )
        .center(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .padding(0)
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        let (background, border, text_color) = if selected {
            (palette.ink.c950, palette.ink.c950, palette.background)
        } else if hovered {
            (palette.ink.c50, palette.ink.c300, palette.ink.c900)
        } else {
            (palette.background, palette.ink.c200, palette.ink.c700)
        };
        iced::widget::button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(on_press)
    .into()
}
