//! Fixed header and all-day lane above the scrollable timeline.

use chrono::Datelike;
use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::{CalendarContext, Message, calendar_divider};
use crate::logic::date_format::{format_weekday_long, format_weekday_short};
use crate::logic::date_key::parse_date_key;
use crate::theme;
use crate::ui::controls::PAGE_SCROLLBAR_GUTTER;
use crate::ui::icons::{Icon, icon};

pub(super) fn header_row<'a>(
    ctx: &CalendarContext<'a>,
    days: &[String],
    axis_width: f32,
) -> (Element<'a, Message>, f32) {
    let is_week = days.len() > 1;
    let height = if is_week { 64.0 } else { 54.0 };
    let p = ctx.p;
    let mut items: Vec<Element<'a, Message>> =
        vec![container(space()).width(Length::Fixed(axis_width)).into()];
    for date_key in days {
        items.push(calendar_divider(&p));
        items.push(if is_week {
            week_day_header(ctx, date_key)
        } else {
            day_header(ctx, date_key)
        });
    }
    let row = row(items)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .align_y(Vertical::Center)
        .padding(Padding {
            right: PAGE_SCROLLBAR_GUTTER,
            ..Padding::ZERO
        });
    (
        container(row)
            .height(Length::Fixed(height))
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(p.background)),
                ..container::Style::default()
            })
            .into(),
        height,
    )
}

fn week_day_header<'a>(ctx: &CalendarContext<'a>, date_key: &str) -> Element<'a, Message> {
    let p = ctx.p;
    let is_today = ctx.is_today(date_key);
    let date = parse_date_key(date_key).expect("valid date");
    let weekday = format_weekday_short(date, ctx.app.settings.locale);
    let palette = p;
    let day_number = date.day();
    let button = iced_button(
        column![
            text(weekday)
                .size(10.5)
                .font(theme::font(Weight::Medium))
                .color(if is_today { p.ink.c950 } else { p.ink.c700 }),
            container(
                text(day_number.to_string())
                    .size(12.0)
                    .font(theme::font(if is_today {
                        Weight::Medium
                    } else {
                        Weight::Normal
                    }))
                    .color(if is_today { p.background } else { p.ink.c850 }),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(if is_today {
                    palette.ink.c950
                } else {
                    Color::TRANSPARENT
                })),
                border: Border::default().rounded(14.0),
                ..container::Style::default()
            }),
        ]
        .spacing(2.0)
        .align_x(Horizontal::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .padding(Padding {
        top: 10.0,
        bottom: 10.0,
        left: 0.0,
        right: 0.0,
    })
    .on_press(Message::CalendarOpenDay(date_key.to_owned()))
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                palette.ink.c50
            } else {
                Color::TRANSPARENT
            })),
            text_color: palette.ink.c950,
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    });
    button.into()
}

fn day_header<'a>(ctx: &CalendarContext<'a>, date_key: &str) -> Element<'a, Message> {
    let p = ctx.p;
    let m = ctx.m;
    let is_today = ctx.is_today(date_key);
    let date = parse_date_key(date_key).expect("valid date");
    let weekday = format_weekday_long(date, ctx.app.settings.locale);
    let task_count = ctx.tasks(date_key).len();
    let circle = container(
        text(date.day().to_string())
            .size(12.0)
            .font(theme::font(if is_today {
                Weight::Medium
            } else {
                Weight::Normal
            }))
            .color(if is_today { p.background } else { p.ink.c850 }),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(if is_today {
            p.ink.c950
        } else {
            p.ink.c100
        })),
        border: Border::default().rounded(14.0),
        ..container::Style::default()
    });
    let left = row![
        circle,
        text(weekday)
            .size(12.0)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c900),
        text((m.calendar.task_count)(task_count))
            .size(10.5)
            .color(p.ink.c700),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center);
    let new_task = new_task_button(ctx, date_key);
    container(
        row![left, space().width(Length::Fill), new_task]
            .width(Length::Fill)
            .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(54.0))
    .padding(Padding {
        top: 8.0,
        bottom: 8.0,
        left: 12.0,
        right: 12.0,
    })
    .into()
}

fn new_task_button<'a>(ctx: &CalendarContext<'a>, date_key: &str) -> Element<'a, Message> {
    let p = ctx.p;
    let label = ctx.m.common.new_task;
    let date = date_key.to_owned();
    let button = iced_button(
        container(
            row![
                icon(Icon::Plus, 12.0, p.ink.c900),
                text(label).size(11.0).color(p.ink.c900),
            ]
            .spacing(4.0)
            .align_y(Vertical::Center),
        )
        .align_y(Vertical::Center),
    )
    .height(Length::Fixed(28.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 10.0,
        right: 10.0,
    })
    .on_press(Message::CalendarCreateAt(date, None))
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                p.ink.c50
            } else {
                p.background
            })),
            text_color: p.ink.c950,
            border: Border::default()
                .color(if hovered { p.ink.c300 } else { p.ink.c250 })
                .width(1.0)
                .rounded(8.0),
            shadow: Shadow::default(),
            snap: true,
        }
    });
    button.into()
}
