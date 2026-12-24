//! Shared sidebar button styles and square icon button helper.

use iced::widget::{button as iced_button, container};
use iced::{Background, Border, Element, Length};

use crate::app::Message;
use crate::theme::Palette;

pub(super) fn icon_button<'a>(
    glyph: Element<'a, Message>,
    size: f32,
    radius: f32,
    hover_background: iced::Color,
    text_color: iced::Color,
    hover_text_color: iced::Color,
    on_press: Message,
) -> Element<'a, Message> {
    let body = container(glyph).center(Length::Fill);
    iced_button(body)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .padding(0)
        .on_press(on_press)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(hover_background)),
                text_color: if hovered {
                    hover_text_color
                } else {
                    text_color
                },
                border: Border::default().rounded(radius),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

pub(super) fn mobile_action_button<'a>(
    glyph: Element<'a, Message>,
    size: f32,
    radius: f32,
    tint: iced::Color,
    hover_background: iced::Color,
    pressed_background: iced::Color,
    on_press: Message,
) -> Element<'a, Message> {
    let body = container(glyph).center(Length::Fill);
    iced_button(body)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .padding(0)
        .on_press(on_press)
        .style(move |_, status| {
            let background = match status {
                iced::widget::button::Status::Hovered => Some(Background::Color(hover_background)),
                iced::widget::button::Status::Pressed => {
                    Some(Background::Color(pressed_background))
                }
                _ => None,
            };
            iced::widget::button::Style {
                background,
                text_color: tint,
                border: Border::default().rounded(radius),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

pub(super) fn sidebar_item_style(
    p: Palette,
    active: bool,
    focus_visible: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        let background = if active {
            p.ink.c250
        } else if hovered || focus_visible {
            p.ink.c200
        } else {
            iced::Color::TRANSPARENT
        };
        iced::widget::button::Style {
            background: Some(Background::Color(background)),
            text_color: if active || focus_visible {
                p.ink.c950
            } else if hovered {
                p.ink.c800
            } else {
                p.ink.c700
            },
            border: Border::default()
                .color(p.ink.c500)
                .width(if focus_visible { 1.0 } else { 0.0 })
                .rounded(8.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    }
}

pub(super) fn rail_item_style(
    p: Palette,
    active: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        let background = if active {
            p.ink.c250
        } else if hovered {
            p.ink.c200
        } else {
            iced::Color::TRANSPARENT
        };
        iced::widget::button::Style {
            background: Some(Background::Color(background)),
            text_color: if active || hovered {
                p.ink.c950
            } else {
                p.ink.c700
            },
            border: Border::default().rounded(8.0),
            shadow: iced::Shadow::default(),
            snap: true,
        }
    }
}
