//! All-day task lane above the scrollable timeline.

use iced::alignment::Horizontal;
use iced::widget::scrollable::Direction;
use iced::widget::{column, container, row, scrollable, space, text};
use iced::{Background, Element, Length, Padding};

use super::chip::{CHIP_HEIGHT, task_chip};
use super::{CalendarContext, Message, calendar_divider, line_divider};
use crate::app::CalendarHoverRegion;
use crate::logic::calendar::CalendarDropTarget;
use crate::ui::controls::{
    PAGE_SCROLLBAR_GUTTER, hover_area, pointer_area, scrollable_style, scrollbar,
};
pub(super) fn all_day_row<'a>(
    ctx: &CalendarContext<'a>,
    days: &[String],
    axis_width: f32,
) -> Element<'a, Message> {
    let p = ctx.p;
    let max_tasks = days
        .iter()
        .map(|date| all_day_count(ctx, date))
        .max()
        .unwrap_or(0);
    let list_height = if max_tasks == 0 {
        0.0
    } else {
        ((max_tasks * 20 + max_tasks.saturating_sub(1) * 2).min(88)) as f32
    };
    let row_height = (46.0_f32).max(12.0 + list_height);
    let label = container(text(ctx.m.common.all_day).size(10.0).color(p.ink.c700))
        .width(Length::Fixed(axis_width))
        .height(Length::Fixed(row_height))
        .align_x(Horizontal::Right)
        .padding(Padding {
            top: 10.0,
            bottom: 0.0,
            left: 0.0,
            right: 10.0,
        });
    let mut items: Vec<Element<'a, Message>> = vec![label.into()];
    for date_key in days {
        items.push(calendar_divider(&p));
        items.push(all_day_cell(ctx, date_key, row_height, list_height));
    }
    container(
        column![
            row(items)
                .width(Length::Fill)
                .height(Length::Fixed(row_height))
                .padding(Padding {
                    right: PAGE_SCROLLBAR_GUTTER,
                    ..Padding::ZERO
                }),
            line_divider(&p),
        ]
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(row_height + 1.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(p.ink.c50)),
        ..container::Style::default()
    })
    .into()
}

fn all_day_count(ctx: &CalendarContext<'_>, date_key: &str) -> usize {
    ctx.tasks(date_key)
        .iter()
        .filter(|task| task.due_time.as_deref().is_none_or(|time| time.is_empty()))
        .count()
}

fn all_day_cell<'a>(
    ctx: &CalendarContext<'a>,
    date_key: &str,
    row_height: f32,
    list_height: f32,
) -> Element<'a, Message> {
    let p = ctx.p;
    let tasks: Vec<&crate::logic::workspace_data::Task> = ctx
        .tasks(date_key)
        .iter()
        .copied()
        .filter(|task| task.due_time.as_deref().is_none_or(|time| time.is_empty()))
        .collect();
    let drop_active = matches!(
        ctx.app.calendar_drop_target(),
        Some(CalendarDropTarget::Date { date_key: active, time: crate::logic::calendar::CalendarDropTime::AllDay })
            if active == date_key
    );
    let background = if drop_active { p.ink.c150 } else { p.ink.c50 };
    let body: Element<'a, Message> = if tasks.is_empty() {
        container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        let mut list = column![].spacing(2.0).width(Length::Fill);
        for task in &tasks {
            list = list.push(task_chip(
                ctx,
                task,
                Length::Fill,
                Length::Fixed(CHIP_HEIGHT),
            ));
        }
        let scroll = scrollable(list)
            .direction(Direction::Vertical(scrollbar()))
            .width(Length::Fill)
            .height(Length::Fixed(list_height))
            .style(scrollable_style(p));
        scroll.into()
    };
    let content = container(body)
        .width(Length::Fill)
        .height(Length::Fixed(row_height))
        .padding(6.0)
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            ..container::Style::default()
        });
    let date = date_key.to_owned();
    let area = pointer_area(content, ctx.app.calendar_drag_active(), move |_, _, _| {
        Message::CalendarCreateAt(date.clone(), None)
    });
    let area: Element<'a, Message> = container(area)
        .width(Length::Fill)
        .height(Length::Fixed(row_height))
        .into();
    if ctx.app.calendar_drag_active() {
        let region = CalendarHoverRegion::AllDayCell(date_key.to_owned());
        let enter = region.clone();
        hover_area(
            area,
            move |_| Message::CalendarHover(enter.clone(), 0.0),
            Message::CalendarHoverExit(region),
        )
    } else {
        area
    }
}
