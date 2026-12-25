//! Week/day timeline: sticky header, all-day lane, and 24-hour grid.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{column, container, row, scrollable, space, stack, text};
use iced::{Background, Border, Element, Length, Padding};

use super::chip::timeline_block;
use super::timeline_all_day::all_day_row;
use super::timeline_axis::axis_column;
use super::timeline_header::header_row;
use super::{CalendarContext, Message, calendar_divider};
use crate::app::{CALENDAR_TIMELINE_ID, CalendarHoverRegion};
use crate::logic::calendar::{
    CalendarDropTarget, CalendarDropTime, TIMELINE_BLOCK_HEIGHT, TIMELINE_HEIGHT,
    TIMELINE_HOUR_HEIGHT, TimelineTask, layout_timeline_refs, parse_timeline_time, timeline_days,
    timeline_time_from_y,
};
use crate::logic::time_format::{TimeFormatPreference, format_time_value};
use crate::theme;
use crate::ui::controls::{
    hover_area, page_scrollbar, pointer_area, rounded_border_overlay, scrollable_style,
};

pub(super) fn timeline_view<'a>(ctx: &CalendarContext<'a>) -> Element<'a, Message> {
    let app = ctx.app;
    let p = ctx.p;
    let days = timeline_days(&ctx.anchor, ctx.mode, app.settings.week_start);
    let axis_width = if app.settings.time_format == TimeFormatPreference::H12 {
        64.0
    } else {
        52.0
    };
    let (header, _) = header_row(ctx, &days, axis_width);
    let all_day = all_day_row(ctx, &days, axis_width);
    let grid = time_grid(ctx, &days, axis_width);
    let scroll = scrollable(grid)
        .id(iced::widget::Id::new(CALENDAR_TIMELINE_ID))
        .direction(Direction::Vertical(page_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(p));
    let card = container(
        column![header, all_day, scroll]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .clip(true)
    .style(move |_| container::Style {
        background: Some(Background::Color(p.background)),
        ..container::Style::default()
    });
    let framed = stack![card, rounded_border_overlay(14.0, p.ink.c200, p.background)]
        .width(Length::Fill)
        .height(Length::Fill);
    container(framed)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 8.0,
            bottom: 12.0,
            left: 12.0,
            right: 12.0,
        })
        .into()
}

fn time_grid<'a>(
    ctx: &CalendarContext<'a>,
    days: &[String],
    axis_width: f32,
) -> Element<'a, Message> {
    let is_week = days.len() > 1;
    let mut items: Vec<Element<'a, Message>> = vec![axis_column(ctx, days, axis_width)];
    for date_key in days {
        items.push(calendar_divider(&ctx.p));
        items.push(timed_column(ctx, date_key, is_week));
    }
    row(items)
        .width(Length::Fill)
        .height(Length::Fixed(TIMELINE_HEIGHT))
        .align_y(Vertical::Top)
        .into()
}

fn timed_column<'a>(
    ctx: &CalendarContext<'a>,
    date_key: &str,
    is_week: bool,
) -> Element<'a, Message> {
    let p = ctx.p;
    let is_today = ctx.is_today(date_key);
    let mut layers: Vec<Element<'a, Message>> = vec![grid_base(&p, is_today)];
    if is_today {
        let top = (ctx.app.calendar_now_minutes.clamp(0, 1439) as f32).min(TIMELINE_HEIGHT - 1.0);
        layers.push(positioned(
            container(space())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(p.ink.c950)),
                    ..container::Style::default()
                })
                .into(),
            top,
            Padding::ZERO,
        ));
    }
    let day_tasks = ctx.tasks(date_key);
    for item in layout_timeline_refs(day_tasks) {
        layers.push(block_layer(ctx, item, is_week));
    }
    if let Some(CalendarDropTarget::Date {
        date_key: active,
        time: CalendarDropTime::At(time),
    }) = ctx.app.calendar_drop_target()
        && active == date_key
        && let Some(minutes) = parse_timeline_time(Some(time.as_str()))
    {
        layers.push(drop_highlight(ctx, time, minutes));
    }
    let column = stack(layers)
        .width(Length::Fill)
        .height(Length::Fixed(TIMELINE_HEIGHT));
    let date = date_key.to_owned();
    let area = pointer_area(
        column,
        ctx.app.calendar_drag_active(),
        move |_, local, _| {
            let due_time = timeline_time_from_y(local.y);
            Message::CalendarCreateAt(date.clone(), Some(due_time))
        },
    );
    let area: Element<'a, Message> = container(area)
        .width(Length::Fill)
        .height(Length::Fixed(TIMELINE_HEIGHT))
        .into();
    if ctx.app.calendar_drag_active() {
        let region = CalendarHoverRegion::TimedColumn(date_key.to_owned());
        let enter = region.clone();
        hover_area(
            area,
            move |point| Message::CalendarHover(enter.clone(), point.y),
            Message::CalendarHoverExit(region),
        )
    } else {
        area
    }
}

fn grid_base<'a>(p: &crate::theme::Palette, is_today: bool) -> Element<'a, Message> {
    let palette = *p;
    let background = if is_today {
        palette.ink.c50
    } else {
        palette.background
    };
    let mut slots = column![].width(Length::Fill).spacing(0.0);
    for slot in 0..48 {
        let line_color = if slot % 2 == 0 {
            palette.line_subtle
        } else {
            palette.ink.c50
        };
        slots = slots.push(
            column![
                container(space())
                    .width(Length::Fill)
                    .height(Length::Fixed(1.0))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(line_color)),
                        ..container::Style::default()
                    }),
                space().width(Length::Fill).height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fixed(30.0))
            .spacing(0.0),
        );
    }
    container(slots)
        .width(Length::Fill)
        .height(Length::Fixed(TIMELINE_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            ..container::Style::default()
        })
        .into()
}

fn block_layer<'a>(
    ctx: &CalendarContext<'a>,
    item: TimelineTask<'_>,
    is_week: bool,
) -> Element<'a, Message> {
    let top = (item.minutes as f32 / 60.0 * TIMELINE_HOUR_HEIGHT)
        .min(TIMELINE_HEIGHT - TIMELINE_BLOCK_HEIGHT - 4.0);
    let block = timeline_block(ctx, item.task, !is_week);
    let mut parts = row![]
        .width(Length::Fill)
        .height(Length::Fixed(TIMELINE_BLOCK_HEIGHT))
        .align_y(Vertical::Center);
    if item.lane > 0 {
        parts = parts.push(space().width(Length::FillPortion(item.lane as u16)));
    }
    parts = parts.push(
        container(block)
            .width(Length::FillPortion(1))
            .height(Length::Fixed(TIMELINE_BLOCK_HEIGHT))
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                left: 2.0,
                right: 2.0,
            }),
    );
    let trailing = item.lanes.saturating_sub(item.lane + 1);
    if trailing > 0 {
        parts = parts.push(space().width(Length::FillPortion(trailing as u16)));
    }
    positioned(parts.into(), top, Padding::ZERO)
}

fn drop_highlight<'a>(
    ctx: &CalendarContext<'a>,
    raw_time: &str,
    minutes: i32,
) -> Element<'a, Message> {
    let p = ctx.p;
    let top = (minutes as f32 / 60.0 * TIMELINE_HOUR_HEIGHT)
        .min(TIMELINE_HEIGHT - TIMELINE_BLOCK_HEIGHT - 4.0);
    let label = format_time_value(
        Some(raw_time),
        ctx.app.settings.locale,
        ctx.app.settings.time_format,
    );
    let mut bg = p.ink.c200;
    bg.a = 0.9;
    let highlight = container(
        text(label)
            .size(10.0)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c850),
    )
    .width(Length::Fill)
    .height(Length::Fixed(TIMELINE_BLOCK_HEIGHT))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border::default().color(p.ink.c400).width(1.0).rounded(7.0),
        ..container::Style::default()
    });
    positioned(
        highlight.into(),
        top,
        Padding {
            left: 4.0,
            right: 4.0,
            ..Padding::ZERO
        },
    )
}

fn positioned<'a>(
    content: Element<'a, Message>,
    top: f32,
    horizontal: Padding,
) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Vertical::Top)
        .padding(Padding {
            top,
            left: horizontal.left,
            right: horizontal.right,
            bottom: 0.0,
        })
        .into()
}
