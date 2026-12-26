//! Inspector property rows and their anchored popovers.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Element, Length};

use super::completed_editor::completed_editor;
use super::due_editor::due_editor;
use super::priority_style::priority_badge;
use super::property_options::{RowPopover, list_popover, priority_popover, property_row};
use super::recurrence_editor::recurrence_editor;
use super::reminder_editor::reminder_editor;
use crate::app::{InspectorPopover, Message, RelayApp};
use crate::logic::recurrence::describe_recurrence;
use crate::logic::time_format::format_time_value;
use crate::logic::workspace_data::{
    Task, format_completed_long, format_due_long, get_priority_option, is_overdue,
};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) const LABEL_WIDTH_ZH: f32 = 60.0;
pub(super) const LABEL_WIDTH_EN: f32 = 84.0;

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
        RowPopover {
            open: open == Some(InspectorPopover::List),
            kind: InspectorPopover::List,
            build_content: Box::new(move |popup_p: &Palette| list_popover(app, task, popup_p)),
        },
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
        RowPopover {
            open: open == Some(InspectorPopover::Priority),
            kind: InspectorPopover::Priority,
            build_content: Box::new(move |popup_p: &Palette| {
                priority_popover(task, locale, popup_p)
            }),
        },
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
        RowPopover {
            open: open == Some(InspectorPopover::Due),
            kind: InspectorPopover::Due,
            build_content: Box::new(move |popup_p: &Palette| due_editor(app, popup_p)),
        },
        locale,
        p,
    ));

    let has_due_time = has_due
        && task
            .due_time
            .as_deref()
            .is_some_and(|value| !value.is_empty());
    let (reminder_label, reminder_active) = match task.reminder_lead_minutes {
        Some(lead) if has_due_time => {
            let label = if lead == 0 {
                m.reminder.at_due_time.to_owned()
            } else {
                (m.reminder.minutes_before)(lead)
            };
            (label, true)
        }
        _ if !has_due_time => (m.reminder.needs_time.to_owned(), false),
        _ => (m.reminder.none.to_owned(), false),
    };
    let reminder_value = value_row(vec![
        icon(Icon::Clock, 16.0, p.ink.c700),
        text(reminder_label)
            .size(12.0)
            .font(theme::font(if reminder_active {
                Weight::Medium
            } else {
                Weight::Normal
            }))
            .color(if reminder_active {
                p.ink.c950
            } else {
                p.ink.c700
            })
            .into(),
    ]);
    rows.push(property_row(
        m.reminder.label,
        reminder_value,
        RowPopover {
            open: open == Some(InspectorPopover::Reminder),
            kind: InspectorPopover::Reminder,
            build_content: Box::new(move |popup_p: &Palette| reminder_editor(app, popup_p)),
        },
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
        RowPopover {
            open: open == Some(InspectorPopover::Repeat),
            kind: InspectorPopover::Repeat,
            build_content: Box::new(move |popup_p: &Palette| recurrence_editor(app, popup_p)),
        },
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
            RowPopover {
                open: open == Some(InspectorPopover::CompletedAt),
                kind: InspectorPopover::CompletedAt,
                build_content: Box::new(move |popup_p: &Palette| completed_editor(app, popup_p)),
            },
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
