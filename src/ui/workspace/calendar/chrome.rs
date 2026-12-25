//! Calendar header: navigation, title, Today, granularity, and view switch.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow};

use super::super::toolbar::toolbar_padding;
use super::super::view_switch::view_mode_switch;
use super::style::{icon_button, subtle_divider};
use super::{CalendarContext, Message, unscheduled};
use crate::logic::calendar::{CalendarMode, week_days};
use crate::logic::date_format::{
    DateMonthStyle, DateWeekdayStyle, DateWithWeekdayOptions, format_date_with_weekday,
    format_month_year, format_week_range,
};
use crate::logic::workspace_view::WorkspaceView;
use crate::theme;

pub(super) fn header<'a>(
    ctx: &CalendarContext<'a>,
    view: &WorkspaceView<'_>,
) -> Element<'a, Message> {
    let app = ctx.app;
    let mode = ctx.mode;
    let mut left_items: Vec<Element<'a, Message>> = Vec::new();
    if !ctx.day_only {
        left_items.push(icon_button(
            crate::ui::icons::Icon::ChevronLeft,
            prev_label(ctx, mode),
            Message::CalendarShift(-1),
            &ctx.p,
        ));
        left_items.push(icon_button(
            crate::ui::icons::Icon::ChevronRight,
            next_label(ctx, mode),
            Message::CalendarShift(1),
            &ctx.p,
        ));
    }
    left_items.push(
        container(
            text(title(ctx, mode))
                .size(13.0)
                .font(theme::font(Weight::Medium))
                .color(ctx.p.ink.c950),
        )
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: if ctx.day_only { 0.0 } else { 8.0 },
            right: 8.0,
        })
        .into(),
    );
    if !ctx.day_only && ctx.anchor.as_ref() != app.today.as_str() {
        left_items.push(today_button(ctx));
    }
    let left = row(left_items).spacing(0.0).align_y(Vertical::Center);

    let mut controls = row![].spacing(8.0).align_y(Vertical::Center);
    let has_unscheduled = !ctx.unscheduled_tasks().is_empty();
    if has_unscheduled {
        controls = controls.push(unscheduled::control(ctx));
    }
    if !ctx.day_only {
        controls = controls.push(mode_switch(ctx, mode));
    }
    if !ctx.day_only || has_unscheduled {
        controls = controls.push(subtle_divider(&ctx.p));
    }
    controls = controls.push(view_mode_switch(app, view, ctx.m, &ctx.p));

    container(
        row![left, space().width(Length::Fill), controls]
            .width(Length::Fill)
            .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .padding(toolbar_padding(app.window_width()))
    .into()
}

fn prev_label(ctx: &CalendarContext<'_>, mode: CalendarMode) -> &'static str {
    match mode {
        CalendarMode::Month => ctx.m.calendar.prev_month,
        CalendarMode::Week => ctx.m.calendar.prev_week,
        CalendarMode::Day => ctx.m.calendar.prev_day,
    }
}

fn next_label(ctx: &CalendarContext<'_>, mode: CalendarMode) -> &'static str {
    match mode {
        CalendarMode::Month => ctx.m.calendar.next_month,
        CalendarMode::Week => ctx.m.calendar.next_week,
        CalendarMode::Day => ctx.m.calendar.next_day,
    }
}

fn title(ctx: &CalendarContext<'_>, mode: CalendarMode) -> String {
    let app = ctx.app;
    let locale = app.settings.locale;
    let date_order = app.settings.date_format;
    match mode {
        CalendarMode::Month => format_month_year(&ctx.anchor, locale, DateMonthStyle::Long),
        CalendarMode::Week => {
            let days = week_days(&ctx.anchor, app.settings.week_start);
            format_week_range(&days[0], &days[6], locale, date_order)
        }
        CalendarMode::Day => format_date_with_weekday(
            &ctx.anchor,
            locale,
            date_order,
            DateWithWeekdayOptions {
                weekday: Some(DateWeekdayStyle::Long),
                month: Some(DateMonthStyle::Long),
                include_year: Some(true),
            },
        ),
    }
}

fn today_button<'a>(ctx: &CalendarContext<'_>) -> Element<'a, Message> {
    let palette = ctx.p;
    iced_button(
        container(
            text(ctx.m.calendar.today)
                .size(11.5)
                .color(palette.ink.c700),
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
    .on_press(Message::CalendarToday)
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                palette.ink.c150
            } else {
                Color::TRANSPARENT
            })),
            text_color: palette.ink.c950,
            border: Border::default().rounded(8.0),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .into()
}

fn mode_switch<'a>(ctx: &CalendarContext<'a>, active: CalendarMode) -> Element<'a, Message> {
    let m = ctx.m;
    let items = [
        (CalendarMode::Month, m.calendar.modes.month),
        (CalendarMode::Week, m.calendar.modes.week),
        (CalendarMode::Day, m.calendar.modes.day),
    ];
    let mut buttons = row![].spacing(2.0).align_y(Vertical::Center);
    for (mode, label) in items {
        let palette = ctx.p;
        let is_active = mode == active;
        let button = iced_button(
            container(
                text(label)
                    .size(11.5)
                    .font(theme::font(if is_active {
                        Weight::Medium
                    } else {
                        Weight::Normal
                    }))
                    .color(if is_active {
                        palette.ink.c950
                    } else {
                        palette.ink.c700
                    }),
            )
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
        )
        .width(Length::Shrink)
        .height(Length::Fixed(28.0))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 10.0,
            right: 10.0,
        })
        .on_press(Message::CalendarModeSelected(mode))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            let background = if is_active {
                palette.ink.c200
            } else if hovered {
                palette.ink.c100
            } else {
                Color::TRANSPARENT
            };
            iced_button::Style {
                background: Some(Background::Color(background)),
                text_color: palette.ink.c950,
                border: Border::default().rounded(9.0),
                shadow: Shadow::default(),
                snap: true,
            }
        });
        buttons = buttons.push(button);
    }
    buttons.into()
}
