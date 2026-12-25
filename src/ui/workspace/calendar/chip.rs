//! Draggable task chips and timeline blocks.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, mouse_area, row, text};
use iced::{Background, Border, Element, Length, Padding};

use super::style::{card_background, card_border, priority_soft};
use super::{CalendarContext, Message};
use crate::logic::time_format::format_time_value;
use crate::logic::workspace_data::{Task, is_overdue};
use crate::theme;
use crate::ui::controls::{ellipsis_text, pointer_area};

pub(super) const CHIP_HEIGHT: f32 = 20.0;

pub(super) fn task_chip<'a>(
    ctx: &CalendarContext<'a>,
    task: &'a Task,
    width: Length,
    height: Length,
) -> Element<'a, Message> {
    let p = ctx.p;
    let selected = ctx.is_selected(task);
    let hovered = ctx.is_hovered_task(task);
    let dragging = ctx.is_dragging(task);
    let background = card_background(task, &p);
    let border = card_border(task, &ctx.app.today, selected, hovered, &p);
    let title_color = if dragging {
        p.ink.c400
    } else if task.done {
        p.ink.c700
    } else {
        p.ink.c900
    };
    let title = container(ellipsis_text(
        task.title.as_str(),
        11.0,
        theme::font(Weight::Medium),
        title_color,
    ))
    .width(Length::Fill);
    let styled = container(title)
        .width(width)
        .height(height)
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 6.0,
            right: 6.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            border: Border::default().color(border).width(1.0).rounded(7.0),
            ..container::Style::default()
        });
    let hover_id = task.id.clone();
    let exit_id = task.id.clone();
    let press_id = task.id.clone();
    let hovered_area = mouse_area(styled)
        .on_enter(Message::CalendarTaskHover(hover_id))
        .on_exit(Message::CalendarTaskHoverExit(exit_id));
    let surface: Element<'a, Message> =
        pointer_area(hovered_area, dragging, move |cursor, local, width| {
            Message::CalendarTaskPressed(press_id.clone(), cursor, local, width)
        });
    super::super::context_menu::task_context_trigger(&task.id, surface)
}

pub(super) fn timeline_block<'a>(
    ctx: &CalendarContext<'a>,
    task: &'a Task,
    show_time: bool,
) -> Element<'a, Message> {
    let p = ctx.p;
    let selected = ctx.is_selected(task);
    let hovered = ctx.is_hovered_task(task);
    let dragging = ctx.is_dragging(task);
    let overdue = is_overdue(task, &ctx.app.today);
    let background = if task.done {
        p.background
    } else {
        priority_soft(task.priority, &p)
    };
    let border = card_border(task, &ctx.app.today, selected, hovered, &p);
    let title_color = if dragging {
        p.ink.c400
    } else if task.done {
        p.ink.c700
    } else {
        p.ink.c950
    };
    let title: Element<'a, Message> = container(ellipsis_text(
        task.title.as_str(),
        11.0,
        theme::font(Weight::Medium),
        title_color,
    ))
    .width(Length::Fill)
    .into();
    let mut content = row![title].align_y(Vertical::Center).spacing(6.0);
    if show_time && let Some(due_time) = task.due_time.as_deref() {
        let time_color = if overdue { p.destructive } else { p.ink.c700 };
        content = content.push(
            text(format_time_value(
                Some(due_time),
                ctx.app.settings.locale,
                ctx.app.settings.time_format,
            ))
            .size(10.0)
            .color(time_color),
        );
    }
    let shadow = theme::shadow::calendar_chip(hovered && !dragging);
    let styled = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 8.0,
            right: 8.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            border: Border::default().color(border).width(1.0).rounded(8.0),
            shadow,
            ..container::Style::default()
        });
    let hover_id = task.id.clone();
    let exit_id = task.id.clone();
    let press_id = task.id.clone();
    let hovered_area = mouse_area(styled)
        .on_enter(Message::CalendarTaskHover(hover_id))
        .on_exit(Message::CalendarTaskHoverExit(exit_id));
    let surface: Element<'a, Message> =
        pointer_area(hovered_area, dragging, move |cursor, local, width| {
            Message::CalendarTaskPressed(press_id.clone(), cursor, local, width)
        });
    super::super::context_menu::task_context_trigger(&task.id, surface)
}
