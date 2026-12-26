//! Date picker panel: optional quick-date column plus the calendar grid.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{Row, button as iced_button, container, space, text};
use iced::{Element, Length, Padding};

use super::calendar::{CalendarProps, calendar_widget};
use super::quick_column_width;
use super::style::{clear_button_style, quick_button_style};
use super::{CALENDAR_HEIGHT, DAY_CELL};
use crate::app::Message;
use crate::logic::i18n::Locale;
use crate::logic::quick_date_options::QuickDateOption;
use crate::logic::week_start::WeekStart;
use crate::theme::{self, Palette};

#[derive(Clone)]
pub struct DatePickerPanelProps<'a> {
    pub date: &'a str,
    pub today: &'a str,
    pub view_month: &'a str,
    pub min_date: Option<&'a str>,
    pub locale: Locale,
    pub week_start: WeekStart,
    pub quick_dates: &'a [QuickDateOption],
    pub show_clear: bool,
    pub clear_label: &'a str,
    pub on_date: fn(String) -> Message,
    pub on_quick: Option<fn(String) -> Message>,
    pub on_clear: Option<Message>,
    pub on_prev_month: Message,
    pub on_next_month: Message,
}

fn quick_button<'a>(
    label: &str,
    active: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let color = if active { p.background } else { p.ink.c800 };
    iced_button(
        container(
            text(label.to_string())
                .size(11.5)
                .font(theme::font(if active {
                    Weight::Medium
                } else {
                    Weight::Normal
                }))
                .color(color)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(DAY_CELL))
    .padding(0)
    .style(quick_button_style(*p, active))
    .on_press(on_press)
    .into()
}

fn quick_column<'a>(props: &DatePickerPanelProps<'_>, p: &Palette) -> Element<'a, Message> {
    let width = quick_column_width(props.locale, props.show_clear);
    let on_pick: fn(String) -> Message = props.on_quick.unwrap_or(props.on_date);
    let mut items: Vec<Element<'a, Message>> = Vec::new();
    for option in props.quick_dates {
        let active = props.date.trim() == option.value;
        items.push(quick_button(
            &option.label,
            active,
            on_pick(option.value.clone()),
            p,
        ));
    }
    if props.show_clear {
        items.push(space().height(Length::Fill).into());
        let can_clear = !props.date.trim().is_empty();
        let color = if can_clear {
            p.ink.c700
        } else {
            theme::scale_alpha(p.ink.c700, 0.4)
        };
        let mut button = iced_button(
            container(
                text(props.clear_label.to_string())
                    .size(11.0)
                    .font(theme::font(Weight::Normal))
                    .color(color),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(DAY_CELL))
        .padding(0)
        .style(clear_button_style(*p));
        if can_clear && let Some(message) = props.on_clear.clone() {
            button = button.on_press(message);
        }
        items.push(button.into());
    }
    container(
        iced::widget::Column::with_children(items)
            .spacing(4.0)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(CALENDAR_HEIGHT))
    .padding(Padding::from([6, 6]))
    .into()
}

pub fn date_picker_panel<'a>(props: DatePickerPanelProps<'_>, p: &Palette) -> Element<'a, Message> {
    let has_quick = !props.quick_dates.is_empty() || props.show_clear;
    let mut panel = Row::new()
        .height(Length::Fixed(CALENDAR_HEIGHT))
        .align_y(Vertical::Top);
    if has_quick {
        panel = panel.push(quick_column(&props, p));
    }
    let calendar = calendar_widget(
        CalendarProps {
            date: props.date,
            today: props.today,
            view_month: props.view_month,
            min_date: props.min_date,
            locale: props.locale,
            week_start: props.week_start,
            on_date: props.on_date,
            on_prev_month: props.on_prev_month.clone(),
            on_next_month: props.on_next_month.clone(),
        },
        p,
    );
    panel.push(calendar).into()
}
