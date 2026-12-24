//! Shared field controls used by the task create/edit dialog.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, text, text_input as iced_text_input};
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::app::Message;
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{TaskPriority, get_priority_option};
use crate::strings::Messages;
use crate::theme::{self, Palette};

pub(super) fn field_label<'a>(label: &'a str, required: bool, p: &Palette) -> Element<'a, Message> {
    let mut parts: Vec<Element<'a, Message>> = vec![
        text(label)
            .size(11.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c800)
            .into(),
    ];
    if required {
        parts.push(
            text("*")
                .size(11.5)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c950)
                .into(),
        );
    }
    row(parts).spacing(3.0).align_y(Vertical::Center).into()
}

pub(super) fn compact_input<'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    width: Length,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let background = if palette.dark {
        theme::mix(palette.background, palette.input, 0.3)
    } else {
        palette.background
    };
    iced_text_input(placeholder, value)
        .padding(Padding::from([6, 8]))
        .size(12.0)
        .font(theme::font(Weight::Normal))
        .width(width)
        .on_input(on_input)
        .style(move |_, status| {
            let border_color = match status {
                iced_text_input::Status::Focused { .. } => palette.ink.c500,
                iced_text_input::Status::Hovered => palette.ink.c400,
                iced_text_input::Status::Active | iced_text_input::Status::Disabled => {
                    palette.ink.c250
                }
            };
            iced_text_input::Style {
                background: Background::Color(background),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                icon: palette.muted_foreground,
                placeholder: palette.muted_foreground,
                value: palette.ink.c950,
                selection: palette.selection,
            }
        })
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

fn priority_dot_color(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}

pub(super) fn priority_field<'a>(
    selected: TaskPriority,
    locale: Locale,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let buttons: Vec<Element<'a, Message>> = [
        TaskPriority::P1,
        TaskPriority::P2,
        TaskPriority::P3,
        TaskPriority::P4,
    ]
    .into_iter()
    .map(|priority| {
        let option = get_priority_option(priority, locale);
        let is_selected = selected == priority;
        let dot = container(iced::widget::space())
            .width(Length::Fixed(6.0))
            .height(Length::Fixed(6.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(priority_dot_color(priority, &palette))),
                border: Border::default().rounded(3.0),
                ..Default::default()
            });
        let desc_color = if is_selected {
            theme::alpha(palette.background, 0.65)
        } else {
            palette.ink.c700
        };
        let content = container(
            row![
                dot,
                text(option.label)
                    .size(12.0)
                    .font(theme::font(Weight::Normal))
                    .wrapping(iced::widget::text::Wrapping::None),
                text(option.description)
                    .size(10.5)
                    .font(theme::font(Weight::Normal))
                    .color(desc_color)
                    .wrapping(iced::widget::text::Wrapping::None),
            ]
            .spacing(6.0)
            .align_y(Vertical::Center),
        )
        .center(Length::Fill);
        iced_button(content)
            .width(Length::Fill)
            .height(Length::Fixed(36.0))
            .padding(0)
            .on_press(Message::TaskDialogPrioritySelected(priority))
            .style(move |_, status| {
                let hovered = matches!(
                    status,
                    iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
                );
                let (background, border, text_color) = if is_selected {
                    (palette.ink.c950, palette.ink.c950, palette.background)
                } else if hovered {
                    (palette.ink.c50, palette.ink.c300, palette.ink.c900)
                } else {
                    (palette.background, palette.ink.c200, palette.ink.c700)
                };
                iced::widget::button::Style {
                    background: Some(Background::Color(background)),
                    text_color,
                    border: Border::default().color(border).width(1.0).rounded(9.0),
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            })
            .into()
    })
    .collect();
    iced::widget::column![
        field_label(m.dialogs.priority_label, false, p),
        row(buttons).spacing(6.0).width(Length::Fill),
    ]
    .spacing(6.0)
    .width(Length::Fill)
    .into()
}
