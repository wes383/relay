//! Six-week month grid styled after the web shadcn Calendar.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space, text};
use iced::{Element, Length, Padding};

use super::style::{day_button_style, day_text_color, ghost_icon_style};
use super::{
    CALENDAR_HEIGHT, CALENDAR_WIDTH, CAPTION_GAP, CAPTION_HEIGHT, DAY_CELL, GRID_WIDTH, WEEK_GAP,
    WEEKDAY_HEIGHT,
};
use crate::app::Message;
use crate::logic::date_format::{DateMonthStyle, format_month_year};
use crate::logic::date_picker::{month_grid_days, month_or_today, picker_weekday_header_labels};
use crate::logic::i18n::Locale;
use crate::logic::week_start::WeekStart;
use crate::theme::{self, Palette};
use crate::ui::icons::{Icon, icon};

pub(super) struct CalendarProps<'a> {
    pub date: &'a str,
    pub today: &'a str,
    pub view_month: &'a str,
    pub min_date: Option<&'a str>,
    pub locale: Locale,
    pub week_start: WeekStart,
    pub on_date: fn(String) -> Message,
    pub on_prev_month: Message,
    pub on_next_month: Message,
}

fn nav_button<'a>(glyph: Icon, message: Message, p: &Palette) -> Element<'a, Message> {
    iced_button(
        container(icon(glyph, 16.0, p.ink.c700))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(DAY_CELL))
    .height(Length::Fixed(DAY_CELL))
    .padding(0)
    .style(ghost_icon_style(*p))
    .on_press(message)
    .into()
}

fn caption_row<'a>(
    month: &str,
    locale: Locale,
    props: &CalendarProps<'_>,
    p: &Palette,
) -> Element<'a, Message> {
    let label = format_month_year(month, locale, DateMonthStyle::Long);
    row![
        nav_button(Icon::ChevronLeft, props.on_prev_month.clone(), p),
        container(
            text(label)
                .size(14.0)
                .font(theme::font(Weight::Medium))
                .color(p.ink.c900)
                .wrapping(iced::widget::text::Wrapping::None)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center),
        nav_button(Icon::ChevronRight, props.on_next_month.clone(), p),
    ]
    .width(Length::Fixed(GRID_WIDTH))
    .height(Length::Fixed(CAPTION_HEIGHT))
    .align_y(Vertical::Center)
    .into()
}

fn weekday_row<'a>(locale: Locale, week_start: WeekStart, p: &Palette) -> Element<'a, Message> {
    let labels = picker_weekday_header_labels(locale, week_start);
    let cells: Vec<Element<'a, Message>> = labels
        .into_iter()
        .map(|label| {
            container(
                text(label)
                    .size(12.8)
                    .font(theme::font(Weight::Normal))
                    .color(p.muted_foreground)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Length::Fixed(DAY_CELL))
            .height(Length::Fixed(WEEKDAY_HEIGHT))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
        })
        .collect();
    row(cells)
        .width(Length::Fixed(GRID_WIDTH))
        .height(Length::Fixed(WEEKDAY_HEIGHT))
        .into()
}

fn day_cell<'a>(
    day: &crate::logic::date_picker::CalendarDay,
    props: &CalendarProps<'_>,
    p: &Palette,
) -> Element<'a, Message> {
    let selected = props.date.trim() == day.date_key;
    let today = props.today == day.date_key;
    let disabled = props
        .min_date
        .is_some_and(|min| day.date_key.as_str() < min);
    let color = day_text_color(*p, selected, !day.in_month, disabled);
    let content = container(
        text(day.day.to_string())
            .size(12.0)
            .font(theme::font(Weight::Normal))
            .color(color),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center);
    let mut button = iced_button(content)
        .width(Length::Fixed(DAY_CELL))
        .height(Length::Fixed(DAY_CELL))
        .padding(0)
        .style(day_button_style(*p, selected, today, disabled));
    if !disabled {
        let next = if selected {
            String::new()
        } else {
            day.date_key.clone()
        };
        button = button.on_press((props.on_date)(next));
    }
    button.into()
}

pub(super) fn calendar_widget<'a>(props: CalendarProps<'_>, p: &Palette) -> Element<'a, Message> {
    let month = month_or_today(props.view_month, props.today);
    let days = month_grid_days(&month, props.week_start);
    let mut weeks: Vec<Element<'a, Message>> = Vec::new();
    for chunk in days.chunks(7) {
        let cells: Vec<Element<'a, Message>> =
            chunk.iter().map(|day| day_cell(day, &props, p)).collect();
        weeks.push(
            row(cells)
                .width(Length::Fixed(GRID_WIDTH))
                .height(Length::Fixed(DAY_CELL))
                .into(),
        );
    }
    let grid = column(weeks)
        .spacing(WEEK_GAP)
        .width(Length::Fixed(GRID_WIDTH));
    let body = column![
        caption_row(&month, props.locale, &props, p),
        space()
            .width(Length::Fill)
            .height(Length::Fixed(CAPTION_GAP)),
        weekday_row(props.locale, props.week_start, p),
        space().width(Length::Fill).height(Length::Fixed(WEEK_GAP)),
        grid,
    ]
    .width(Length::Fixed(GRID_WIDTH));
    container(body)
        .padding(Padding::from([8, 8]))
        .width(Length::Fixed(CALENDAR_WIDTH))
        .height(Length::Fixed(CALENDAR_HEIGHT))
        .into()
}
