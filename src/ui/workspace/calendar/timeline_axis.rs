//! Timeline hour axis and hovered-time bubble.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{container, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, Vector};

use super::{CalendarContext, Message};
use crate::logic::calendar::{
    TIMELINE_BLOCK_HEIGHT, TIMELINE_HEIGHT, TIMELINE_HOUR_HEIGHT, parse_timeline_time,
};
use crate::logic::time_format::format_time_value;
use crate::theme;
pub(super) fn axis_column<'a>(
    ctx: &CalendarContext<'a>,
    days: &[String],
    axis_width: f32,
) -> Element<'a, Message> {
    let p = ctx.p;
    let app = ctx.app;
    let mut layers: Vec<Element<'a, Message>> = vec![
        container(space())
            .width(Length::Fixed(axis_width))
            .height(Length::Fixed(TIMELINE_HEIGHT))
            .into(),
    ];
    for hour in 0..24 {
        let value = format!("{hour:02}:00");
        let label = format_time_value(
            Some(value.as_str()),
            app.settings.locale,
            app.settings.time_format,
        );
        let top = if hour == 0 {
            6.0
        } else {
            hour as f32 * TIMELINE_HOUR_HEIGHT - 7.0
        };
        layers.push(
            container(text(label).size(10.0).color(p.ink.c700))
                .width(Length::Fixed(axis_width))
                .height(Length::Fill)
                .align_y(Vertical::Top)
                .align_x(Horizontal::Right)
                .padding(Padding {
                    top,
                    bottom: 0.0,
                    left: 0.0,
                    right: 10.0,
                })
                .into(),
        );
    }
    if let Some(minutes) = hovered_timeline_minutes(ctx, days) {
        let block_top = (minutes as f32 / 60.0 * TIMELINE_HOUR_HEIGHT)
            .min(TIMELINE_HEIGHT - TIMELINE_BLOCK_HEIGHT - 4.0);
        let bubble_top = block_top + TIMELINE_BLOCK_HEIGHT / 2.0 - 9.0;
        let value = crate::logic::calendar::format_timeline_time(minutes);
        let label = format_time_value(
            Some(value.as_str()),
            app.settings.locale,
            app.settings.time_format,
        );
        let bubble = container(
            text(label)
                .size(10.0)
                .font(theme::font(Weight::Medium))
                .color(p.background),
        )
        .padding(Padding {
            top: 3.0,
            bottom: 3.0,
            left: 6.0,
            right: 6.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(p.ink.c950)),
            border: Border::default().rounded(5.0),
            shadow: Shadow {
                color: Color::from_rgba(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0, 0.16),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 6.0,
            },
            ..container::Style::default()
        });
        layers.push(
            container(bubble)
                .width(Length::Fixed(axis_width))
                .height(Length::Fill)
                .align_y(Vertical::Top)
                .align_x(Horizontal::Right)
                .padding(Padding {
                    top: bubble_top,
                    right: 4.0,
                    ..Padding::ZERO
                })
                .into(),
        );
    }
    stack(layers)
        .width(Length::Fixed(axis_width))
        .height(Length::Fixed(TIMELINE_HEIGHT))
        .into()
}

fn hovered_timeline_minutes(ctx: &CalendarContext<'_>, days: &[String]) -> Option<i32> {
    if ctx.app.calendar_drag_active() {
        return None;
    }
    let hovered = ctx.app.calendar_hovered_task()?;
    for date in days {
        if let Some(task) = ctx.tasks(date).iter().find(|task| task.id == hovered) {
            return parse_timeline_time(task.due_time.as_deref());
        }
    }
    None
}
