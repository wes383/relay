//! Inspector completion footer with keyboard hint.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use crate::app::Message;
use crate::logic::workspace_data::Task;
use crate::strings::Messages;
use crate::theme::{self, Palette, RADIUS_KBD};
use crate::ui::icons::{Icon, icon};

pub(super) fn footer<'a>(
    task: &'a Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let done = task.done;
    let task_id = task.id.clone();
    let label = if done {
        m.common.mark_incomplete
    } else {
        m.common.mark_complete
    };
    let glyph = if done { Icon::RotateCcw } else { Icon::Check };
    let left = row![
        icon(glyph, 15.0, palette.ink.c750),
        text(label)
            .size(12.0)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c900),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center);
    let right = row![
        kbd_text("Ctrl", p),
        kbd_glyph(icon(Icon::CornerDownLeft, 10.0, palette.ink.c700), p),
    ]
    .spacing(4.0)
    .align_y(Vertical::Center);
    let button = iced_button(
        container(
            row![left, space().width(Length::Fill), right]
                .width(Length::Fill)
                .align_y(Vertical::Center),
        )
        .center_y(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 14.0,
        right: 14.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: Some(Background::Color(if hovered {
                palette.ink.c50
            } else {
                palette.background
            })),
            text_color: palette.ink.c900,
            border: Border {
                color: if hovered {
                    palette.ink.c300
                } else {
                    palette.ink.c250
                },
                width: 1.0,
                radius: 11.0.into(),
            },
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(Message::ToggleTask(task_id));
    container(button)
        .width(Length::Fill)
        .height(Length::Shrink)
        .padding(Padding::from(16))
        .into()
}

/// Shared keycap height so text and glyph pills (Ctrl / ↵) align at 19 px.
const KBD_HEIGHT: f32 = 19.0;

fn kbd_frame<'a>(content: Element<'a, Message>, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(content)
        .height(Length::Fixed(KBD_HEIGHT))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 6.0,
            right: 6.0,
        })
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.muted)),
            border: Border {
                color: palette.border,
                width: 1.0,
                radius: RADIUS_KBD.into(),
            },
            ..Default::default()
        })
        .into()
}

fn kbd_text<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    kbd_frame(
        text(label)
            .size(10.5)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700)
            .into(),
        p,
    )
}

fn kbd_glyph<'a>(glyph: Element<'a, Message>, p: &Palette) -> Element<'a, Message> {
    kbd_frame(glyph, p)
}
