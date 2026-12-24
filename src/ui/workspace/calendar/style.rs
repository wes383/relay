//! Shared calendar visual tokens and small button builders.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::tooltip::Position;
use iced::widget::{button as iced_button, container, text};
use iced::{Background, Border, Color, Element, Length, Shadow};

use crate::app::Message;
use crate::logic::workspace_data::{Task, TaskPriority};
use crate::theme::{self, Palette};
use crate::ui::controls::tooltip;
use crate::ui::icons::{Icon, icon};

pub const WEEKDAY_HEADER_HEIGHT: f32 = 27.0;

pub fn priority_soft(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1_soft,
        TaskPriority::P2 => p.p2_soft,
        TaskPriority::P3 => p.p3_soft,
        TaskPriority::P4 => p.background,
    }
}

pub fn card_background(task: &Task, p: &Palette) -> Color {
    if task.done || task.priority == TaskPriority::P4 {
        p.background
    } else {
        priority_soft(task.priority, p)
    }
}

pub fn card_border(task: &Task, today: &str, selected: bool, hovered: bool, p: &Palette) -> Color {
    if selected {
        p.ink.c400
    } else if crate::logic::workspace_data::is_overdue(task, today) {
        if hovered {
            p.danger_line_hover
        } else {
            p.danger_line
        }
    } else if hovered {
        p.ink.c300
    } else {
        p.line_subtle
    }
}

pub fn icon_button<'a>(
    glyph: Icon,
    label: &'a str,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let button = iced_button(container(icon(glyph, 16.0, palette.ink.c700)).center(Length::Fill))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(0)
        .on_press(on_press)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            iced_button::Style {
                background: Some(Background::Color(if hovered {
                    palette.ink.c150
                } else {
                    Color::TRANSPARENT
                })),
                text_color: palette.ink.c950,
                border: Border::default().rounded(8.0),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    tooltip(button, label, Position::Bottom, p)
}

pub fn date_circle_button<'a>(
    label: String,
    today: bool,
    muted: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let text_color = if today {
        palette.background
    } else if muted {
        palette.ink.c700
    } else {
        palette.ink.c850
    };
    iced_button(
        container(
            text(label)
                .size(11.0)
                .font(theme::font(if today {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(text_color),
        )
        .width(Length::Fixed(20.0))
        .height(Length::Fixed(20.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center),
    )
    .width(Length::Fixed(20.0))
    .height(Length::Fixed(20.0))
    .padding(0)
    .on_press(on_press)
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        let background = if today {
            palette.ink.c950
        } else if hovered {
            palette.ink.c150
        } else {
            Color::TRANSPARENT
        };
        iced_button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border::default().rounded(10.0),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .into()
}

pub fn subtle_divider<'a>(p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(iced::widget::space())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(14.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c250)),
            ..container::Style::default()
        })
        .into()
}
