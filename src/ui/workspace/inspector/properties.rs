//! Inspector property rows and their anchored popovers.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, text};
use iced::{Background, Border, Color, Element, Length, Padding};

use super::completed_editor::completed_editor;
use super::due_editor::due_editor;
use super::priority_style::priority_badge;
use super::property_options::{list_popover, priority_popover};
use super::recurrence_editor::recurrence_editor;
use super::style::{date_time_popover_options, inspector_popover_options, popover_align};
use crate::app::{InspectorPopover, Message, RelayApp};
use crate::logic::i18n::Locale;
use crate::logic::recurrence::describe_recurrence;
use crate::logic::time_format::format_time_value;
use crate::logic::workspace_data::{
    Task, format_completed_long, format_due_long, get_priority_option, is_overdue,
};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::popover_with_options;

const LABEL_WIDTH_ZH: f32 = 60.0;
const LABEL_WIDTH_EN: f32 = 84.0;

pub(super) fn properties_section<'a>(
    app: &'a RelayApp,
    task: &'a Task,
    p: &Palette,
) -> Element<'a, Message> {
    let m = messages(app.settings.locale);
    let open = app.inspector().popover;
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    let time_format = app.settings.time_format;
    let mut rows: Vec<Element<'a, Message>> = Vec::new();

    let list = app.data.lists.iter().find(|item| item.id == task.list_id);
    let list_value = match list {
        Some(item) => {
            let parts: Vec<Element<'a, Message>> = vec![
                icon(item.icon.icon(), 16.0, p.ink.c700),
                text(item.name.clone())
                    .size(12.0)
                    .font(theme::font(Weight::Normal))
                    .color(p.ink.c900)
                    .into(),
            ];
            value_row(parts)
        }
        None => text(m.common.uncategorized)
            .size(12.0)
            .color(p.ink.c700)
            .into(),
    };
    rows.push(property_row(
        m.inspector.list,
        list_value,
        open == Some(InspectorPopover::List),
        list_popover(app, task, p),
        InspectorPopover::List,
        locale,
        p,
    ));

    let priority = get_priority_option(task.priority, locale);
    let priority_value = value_row(vec![
        priority_badge(priority.label, task.priority, p),
        text(priority.description)
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into(),
    ]);
    rows.push(property_row(
        m.inspector.priority,
        priority_value,
        open == Some(InspectorPopover::Priority),
        priority_popover(task, locale, p),
        InspectorPopover::Priority,
        locale,
        p,
    ));

    let has_due = task
        .due_date
        .as_deref()
        .is_some_and(|value| !value.is_empty());
    let due_label = format_due_long(task, &app.today, locale, date_order);
    let due_color = if has_due || is_overdue(task, &app.today) {
        p.ink.c950
    } else {
        p.ink.c700
    };
    let mut due_parts: Vec<Element<'a, Message>> = vec![
        icon(Icon::CalendarDays, 16.0, p.ink.c700),
        text(due_label)
            .size(12.0)
            .font(theme::font(if has_due {
                Weight::Medium
            } else {
                Weight::Normal
            }))
            .color(due_color)
            .into(),
    ];
    if has_due
        && task
            .due_time
            .as_deref()
            .is_some_and(|value| !value.is_empty())
    {
        due_parts.push(
            text(format_time_value(
                task.due_time.as_deref(),
                locale,
                time_format,
            ))
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into(),
        );
    }
    rows.push(property_row(
        m.inspector.due_date,
        value_row(due_parts),
        open == Some(InspectorPopover::Due),
        due_editor(app, p),
        InspectorPopover::Due,
        locale,
        p,
    ));

    let repeat_label = describe_recurrence(task.recurrence.as_ref(), locale, Some(date_order));
    let repeat_value: Element<'a, Message> = row![
        icon(Icon::Repeat, 16.0, p.ink.c700),
        container(
            text(repeat_label)
                .size(12.0)
                .font(theme::font(if task.recurrence.is_some() {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(if task.recurrence.is_some() {
                    p.ink.c950
                } else {
                    p.ink.c700
                }),
        )
        .width(Length::Fill),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into();
    rows.push(property_row(
        m.inspector.repeat,
        repeat_value,
        open == Some(InspectorPopover::Repeat),
        recurrence_editor(app, p),
        InspectorPopover::Repeat,
        locale,
        p,
    ));

    if task.done {
        let completed = format_completed_long(
            task.completed_at,
            &app.today,
            locale,
            date_order,
            time_format,
        );
        let completed_value = value_row(vec![
            icon(Icon::CircleCheck, 16.0, p.ink.c700),
            text(completed)
                .size(12.0)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c950)
                .into(),
        ]);
        rows.push(property_row(
            m.inspector.completed_at,
            completed_value,
            open == Some(InspectorPopover::CompletedAt),
            completed_editor(app, p),
            InspectorPopover::CompletedAt,
            locale,
            p,
        ));
    }

    column(rows).spacing(2.0).width(Length::Fill).into()
}

fn value_row<'a>(parts: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    row(parts)
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .into()
}

fn property_row<'a>(
    label: &'a str,
    value: Element<'a, Message>,
    open: bool,
    popover_content: Element<'a, Message>,
    kind: InspectorPopover,
    locale: Locale,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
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
        InspectorPopover::List | InspectorPopover::Priority | InspectorPopover::Repeat => {
            inspector_popover_options()
        }
    };
    let anchored = popover_with_options(
        trigger,
        popover_content,
        open,
        Message::InspectorPopoverClose,
        popover_align(),
        options,
        p,
    );
    let label_width = if locale == Locale::En {
        LABEL_WIDTH_EN
    } else {
        LABEL_WIDTH_ZH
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
