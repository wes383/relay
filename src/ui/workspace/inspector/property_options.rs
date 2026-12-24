//! Option-list popovers for choosing a task's list or priority.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, space, text};
use iced::{Background, Border, Element, Length};

use super::priority_style::priority_dot;
use crate::app::{Message, RelayApp};
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{Task, get_priority_options};
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) fn list_popover<'a>(
    app: &'a RelayApp,
    task: &Task,
    p: &Palette,
) -> Element<'a, Message> {
    let rows: Vec<Element<'a, Message>> = app
        .data
        .lists
        .iter()
        .map(|item| {
            let selected = item.id == task.list_id;
            let mut parts: Vec<Element<'a, Message>> = vec![
                icon(item.icon.icon(), 14.0, p.ink.c700),
                container(
                    text(item.name.clone())
                        .size(12.0)
                        .font(theme::font(Weight::Normal))
                        .color(p.ink.c900),
                )
                .width(Length::Fill)
                .clip(true)
                .into(),
            ];
            if selected {
                parts.push(icon(Icon::Check, 14.0, p.ink.c950));
            }
            super::style::option_button(
                row(parts)
                    .spacing(8.0)
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                false,
                Message::InspectorListSelected(item.id.clone()),
                p,
            )
        })
        .collect();
    column(rows).spacing(2.0).width(Length::Fill).into()
}

pub(super) fn priority_popover<'a>(
    task: &Task,
    locale: Locale,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let rows: Vec<Element<'a, Message>> = get_priority_options(locale)
        .into_iter()
        .map(|option| {
            let selected = option.id == task.priority;
            let (label_color, desc_color, check_color) = if selected {
                (
                    palette.background,
                    theme::alpha(palette.background, 0.65),
                    palette.background,
                )
            } else {
                (palette.ink.c900, palette.ink.c700, palette.ink.c900)
            };
            let dot = container(space())
                .width(Length::Fixed(8.0))
                .height(Length::Fixed(8.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(priority_dot(option.id, &palette))),
                    border: Border::default().rounded(4.0),
                    ..Default::default()
                });
            let mut parts: Vec<Element<'a, Message>> = vec![
                dot.into(),
                text(option.label)
                    .size(12.0)
                    .font(theme::font(Weight::Medium))
                    .color(label_color)
                    .into(),
                container(
                    text(option.description)
                        .size(11.5)
                        .font(theme::font(Weight::Normal))
                        .color(desc_color),
                )
                .width(Length::Fill)
                .into(),
            ];
            if selected {
                parts.push(icon(Icon::Check, 14.0, check_color));
            }
            super::style::option_button(
                row(parts)
                    .spacing(8.0)
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                selected,
                Message::InspectorPrioritySelected(option.id),
                &palette,
            )
        })
        .collect();
    column(rows).spacing(2.0).width(Length::Fill).into()
}
