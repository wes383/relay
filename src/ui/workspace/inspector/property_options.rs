//! Option-list popovers for choosing a task's list or priority.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space, text};
use iced::{Background, Border, Color, Element, Length, Padding};

use super::priority_style::priority_dot;
use super::style::{date_time_popover_options, inspector_popover_options, popover_align};
use crate::app::{InspectorPopover, Message, RelayApp};
use crate::logic::i18n::Locale;
use crate::logic::workspace_data::{Task, get_priority_options};
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::popover_with_options;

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
                    theme::scale_alpha(palette.background, 0.65),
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

/// Popover configuration attached to one inspector property row.
pub(super) struct RowPopover<'a> {
    pub open: bool,
    pub kind: InspectorPopover,
    pub build_content: crate::ui::overlay::OverlayContentBuilder<'a, Message>,
}

pub(super) fn property_row<'a>(
    label: &'a str,
    value: Element<'a, Message>,
    popover: RowPopover<'a>,
    locale: Locale,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let RowPopover {
        open,
        kind,
        build_content,
    } = popover;
    let value_row = row![
        container(value).width(Length::Fill),
        icon(Icon::ChevronDown, 14.0, palette.ink.c400),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center)
    .width(Length::Fill);
    let trigger = iced_button(container(value_row).width(Length::Fill))
        .width(Length::Fill)
        .height(Length::Shrink)
        .padding(Padding {
            top: 6.0,
            bottom: 6.0,
            left: 6.0,
            right: 6.0,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            let background = if open || hovered {
                palette.ink.c150
            } else {
                Color::TRANSPARENT
            };
            iced::widget::button::Style {
                background: Some(Background::Color(background)),
                text_color: palette.ink.c900,
                border: Border::default().rounded(7.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::InspectorPopoverOpen(kind));
    let options = match kind {
        InspectorPopover::Due | InspectorPopover::CompletedAt => date_time_popover_options(locale),
        InspectorPopover::List
        | InspectorPopover::Priority
        | InspectorPopover::Reminder
        | InspectorPopover::Repeat => inspector_popover_options(),
    };
    let anchored = popover_with_options(
        trigger,
        build_content,
        open,
        Message::InspectorPopoverClose,
        popover_align(),
        options,
        p,
    );
    let label_width = if locale == Locale::En {
        super::properties::LABEL_WIDTH_EN
    } else {
        super::properties::LABEL_WIDTH_ZH
    };
    row![
        container(
            text(label)
                .size(11.5)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fixed(label_width)),
        container(anchored).width(Length::Fill),
    ]
    .spacing(12.0)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}
