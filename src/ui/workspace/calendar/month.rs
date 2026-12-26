//! Month grid calendar view matching the web cell capacity and drop rules.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{button as iced_button, column, container, row, scrollable, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::super::toolbar::toolbar_padding;
use super::chip::{CHIP_HEIGHT, task_chip};
use super::style::date_circle_button;
use super::{CalendarContext, Message};
use crate::app::CalendarHoverRegion;
use crate::logic::calendar::{
    CalendarDropTarget, MONTH_CELL_PADDING_BOTTOM, MONTH_MORE_HEIGHT, MONTH_WEEKDAY_HEADER_HEIGHT,
    month_row_height, month_task_limits, month_weeks,
};
use crate::logic::date_format::get_weekday_header_labels;
use crate::logic::layout;
use crate::logic::titlebar::TITLEBAR_HEIGHT;
use crate::theme;
use crate::ui::controls::{
    hover_area, page_scrollbar, pointer_area, rounded_border_overlay, scrollable_style,
};

pub(super) fn month_view<'a>(ctx: &CalendarContext<'a>) -> Element<'a, Message> {
    let p = ctx.p;
    let week_start = ctx.app.settings.week_start;
    let weeks = month_weeks(&ctx.anchor, week_start);
    let row_count = weeks.len().max(1);
    let row_height = month_row_height(body_height(ctx), row_count);
    let labels = get_weekday_header_labels(ctx.app.settings.locale, week_start);
    let header_cells: Vec<Element<'a, Message>> = labels
        .into_iter()
        .map(|label| {
            container(
                text(label)
                    .size(10.5)
                    .font(theme::font(Weight::Medium))
                    .color(p.ink.c700),
            )
            .width(Length::Fill)
            .padding(Padding {
                top: 6.0,
                bottom: 6.0,
                left: 8.0,
                right: 8.0,
            })
            .into()
        })
        .collect();
    let weekday_header = container(row(header_cells).width(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fixed(MONTH_WEEKDAY_HEADER_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(p.ink.c50)),
            ..container::Style::default()
        });

    let mut grid = column![weekday_header, horizontal_divider(&p)]
        .width(Length::Fill)
        .spacing(0.0);
    for (row_index, week) in weeks.iter().enumerate() {
        let mut cells: Vec<Element<'a, Message>> = Vec::with_capacity(13);
        for (column_index, day) in week.iter().enumerate() {
            if column_index > 0 {
                cells.push(vertical_divider(&p));
            }
            cells.push(month_day_cell(ctx, day, row_height));
        }
        grid = grid.push(
            row(cells)
                .width(Length::Fill)
                .height(Length::Fixed(row_height)),
        );
        if row_index + 1 < row_count {
            grid = grid.push(horizontal_divider(&p));
        }
    }
    let card_height = 2.0
        + MONTH_WEEKDAY_HEADER_HEIGHT
        + 1.0
        + row_height * row_count as f32
        + (row_count.saturating_sub(1)) as f32;
    let card = container(grid)
        .width(Length::Fill)
        .height(Length::Fixed(card_height))
        .style(move |_| container::Style {
            background: Some(Background::Color(p.background)),
            ..container::Style::default()
        });
    let framed = stack![
        card,
        rounded_border_overlay(14.0, p.line_subtle, p.background)
    ]
    .width(Length::Fill)
    .height(Length::Fixed(card_height));
    let scroll = scrollable(framed)
        .direction(Direction::Vertical(page_scrollbar()))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scrollable_style(p));
    container(scroll)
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

fn body_height(ctx: &CalendarContext<'_>) -> f32 {
    let app = ctx.app;
    let width = app.window_width();
    let outer = layout::outer_padding(width, app.layout.sidebar_collapsed);
    let header_pad = toolbar_padding(width);
    let header_height = header_pad.top + 28.0 + header_pad.bottom;
    let borders = if layout::card_chrome(width) { 2.0 } else { 0.0 };
    // The window height reported by winit includes the in-app 38 px title bar
    // rendered by `window_shell_view`; subtract it so the month card fits the
    // remaining calendar body instead of overflowing by one title bar height.
    app.window_height() - TITLEBAR_HEIGHT - outer.top - outer.bottom - borders - header_height
}

fn month_day_cell<'a>(
    ctx: &CalendarContext<'a>,
    day: &crate::logic::calendar::MonthDay,
    row_height: f32,
) -> Element<'a, Message> {
    let p = ctx.p;
    let date_key = day.date_key.clone();
    let is_today = ctx.is_today(&date_key);
    let drop_active = matches!(
        ctx.app.calendar_drop_target(),
        Some(CalendarDropTarget::Date { date_key: active, .. }) if active == &date_key
    );
    let background = if drop_active {
        p.ink.c150
    } else if day.in_month {
        p.background
    } else {
        p.ink.c50
    };
    let date = date_circle_button(
        day.day.to_string(),
        is_today,
        !day.in_month,
        Message::CalendarOpenDay(date_key.clone()),
        &p,
    );
    let header = row![date, space().width(Length::Fill)]
        .width(Length::Fill)
        .align_y(Vertical::Center);
    let tasks = ctx.tasks(&date_key);
    let (without_more, with_more) = month_task_limits(row_height);
    let exceeds = tasks.len() > without_more;
    let visible_count = tasks
        .len()
        .min(if exceeds { with_more } else { without_more });
    let mut chips = column![].spacing(2.0).width(Length::Fill);
    for task in tasks.iter().take(visible_count) {
        chips = chips.push(task_chip(
            ctx,
            task,
            Length::Fill,
            Length::Fixed(CHIP_HEIGHT),
        ));
    }
    if tasks.len() > visible_count {
        chips = chips.push(more_button(ctx, &date_key, tasks.len() - visible_count));
    }
    let content = column![header, chips]
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 6.0,
            bottom: MONTH_CELL_PADDING_BOTTOM,
            left: 6.0,
            right: 6.0,
        })
        .spacing(4.0);
    let press_date = date_key.clone();
    let area = pointer_area(content, ctx.app.calendar_drag_active(), move |_, _, _| {
        Message::CalendarCreateAt(press_date.clone(), None)
    });
    let content: Element<'a, Message> = container(area)
        .width(Length::Fill)
        .height(Length::Fixed(row_height))
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            ..container::Style::default()
        })
        .into();
    if ctx.app.calendar_drag_active() {
        let region = CalendarHoverRegion::MonthCell(date_key);
        let enter_region = region.clone();
        hover_area(
            content,
            move |_| Message::CalendarHover(enter_region.clone(), 0.0),
            Message::CalendarHoverExit(region),
        )
    } else {
        content
    }
}

fn more_button<'a>(
    ctx: &CalendarContext<'a>,
    date_key: &str,
    remaining: usize,
) -> Element<'a, Message> {
    let p = ctx.p;
    let label = (ctx.m.calendar.more)(remaining);
    let date = date_key.to_owned();
    iced_button(
        container(text(label).size(10.5).color(p.ink.c700))
            .width(Length::Fill)
            .align_x(Horizontal::Left)
            .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(MONTH_MORE_HEIGHT))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 4.0,
        right: 4.0,
    })
    .on_press(Message::CalendarDayPanelOpen(date))
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                p.ink.c150
            } else {
                Color::TRANSPARENT
            })),
            text_color: p.ink.c950,
            border: Border::default().rounded(6.0),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .into()
}

fn vertical_divider<'a>(p: &crate::theme::Palette) -> Element<'a, Message> {
    let palette = *p;
    container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.line_subtle)),
            ..container::Style::default()
        })
        .into()
}

fn horizontal_divider<'a>(p: &crate::theme::Palette) -> Element<'a, Message> {
    let palette = *p;
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.line_subtle)),
            ..container::Style::default()
        })
        .into()
}
