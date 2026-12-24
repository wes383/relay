//! Scrollable hour/minute/(AM·PM) picker columns for [`super::time_picker`].

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{button as iced_button, column, container, row, scrollable, text};
use iced::{Element, Length, Padding};

use super::style::time_option_button_style;
use super::time_picker::{LIST_HEIGHT, OPTION_GAP, OPTION_HEIGHT, TimePickerIds};
use crate::app::Message;
use crate::logic::i18n::Locale;
use crate::logic::time_format::{
    TimeFormatPreference, parse_clock_time, time_from_hour_12, time_picker_selected_indices,
    time_with_hour, time_with_minute, time_with_period,
};
use crate::theme::{self, Palette};
use crate::ui::controls::{menu_scrollbar, scrollable_style};

const HOUR_WIDTH: f32 = 68.0;
const MINUTE_WIDTH: f32 = 68.0;
const PERIOD_WIDTH: f32 = 52.0;
const COLUMN_GAP: f32 = 4.0;
const PANEL_PADDING: f32 = 8.0;

pub(super) fn time_picker_panel<'a>(
    value: &str,
    format: TimeFormatPreference,
    locale: Locale,
    ids: TimePickerIds,
    on_change: fn(String) -> Message,
    p: &Palette,
) -> Element<'a, Message> {
    let parsed = parse_clock_time(value);
    let (selected_hour, selected_minute, selected_period) =
        time_picker_selected_indices(value, format);
    let is_pm = parsed.is_some_and(|(hour, _)| hour >= 12);

    let hour_options: Vec<Element<'a, Message>> = match format {
        TimeFormatPreference::H24 => (0..24)
            .map(|hour| {
                option_button(
                    format!("{hour:02}"),
                    selected_hour == Some(hour),
                    (on_change)(time_with_hour(value, hour as u32)),
                    p,
                )
            })
            .collect(),
        TimeFormatPreference::H12 => (0..12)
            .map(|index| {
                let display = if index == 0 { 12 } else { index };
                option_button(
                    format!("{display:02}"),
                    selected_hour == Some(index),
                    (on_change)(time_from_hour_12(value, display as u32, is_pm)),
                    p,
                )
            })
            .collect(),
    };
    let minute_options: Vec<Element<'a, Message>> = (0..60)
        .map(|minute| {
            option_button(
                format!("{minute:02}"),
                selected_minute == Some(minute),
                (on_change)(time_with_minute(value, minute as u32)),
                p,
            )
        })
        .collect();

    let dp = crate::strings::messages(locale).date_picker;
    let mut columns = vec![
        option_column(ids.hour, dp.hour_column_label, hour_options, HOUR_WIDTH, p),
        option_column(
            ids.minute,
            dp.minute_column_label,
            minute_options,
            MINUTE_WIDTH,
            p,
        ),
    ];
    let mut panel_width = HOUR_WIDTH + COLUMN_GAP + MINUTE_WIDTH;
    if format == TimeFormatPreference::H12 {
        let labels = [dp.period_am, dp.period_pm];
        let period_options: Vec<Element<'a, Message>> = labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let pm = index == 1;
                option_button(
                    label.to_string(),
                    selected_period == Some(index),
                    (on_change)(time_with_period(value, pm)),
                    p,
                )
            })
            .collect();
        columns.push(option_column(
            ids.period,
            "",
            period_options,
            PERIOD_WIDTH,
            p,
        ));
        panel_width += COLUMN_GAP + PERIOD_WIDTH;
    }
    let body = row(columns).spacing(COLUMN_GAP).width(Length::Shrink);
    // The 24-hour minute column overflows and reserves an 8 px scrollbar
    // gutter on the right; the 12-hour period column does not scroll, so the
    // panel must supply the matching inset itself.
    let right_padding = if format == TimeFormatPreference::H12 {
        PANEL_PADDING
    } else {
        0.0
    };
    container(body)
        .padding(Padding {
            top: PANEL_PADDING,
            right: right_padding,
            bottom: PANEL_PADDING,
            left: PANEL_PADDING,
        })
        .width(Length::Fixed(panel_width + PANEL_PADDING + right_padding))
        .into()
}

fn option_button<'a>(
    label: String,
    selected: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let color = if selected { p.background } else { p.ink.c900 };
    let weight = if selected {
        Weight::Medium
    } else {
        Weight::Normal
    };
    iced_button(
        container(
            text(label)
                .size(12.0)
                .font(theme::font(weight))
                .color(color),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(OPTION_HEIGHT))
    .padding(0)
    .style(time_option_button_style(*p, selected))
    .on_press(on_press)
    .into()
}

fn option_column<'a>(
    id: &'static str,
    header: &'static str,
    options: Vec<Element<'a, Message>>,
    width: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let header = container(
        text(header)
            .size(10.5)
            .font(theme::font(Weight::Medium))
            .color(p.muted_foreground),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(16.0))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center);
    let list = scrollable(column(options).spacing(OPTION_GAP).width(Length::Fill))
        .id(iced::widget::Id::new(id))
        .direction(Direction::Vertical(menu_scrollbar()))
        .width(Length::Fixed(width))
        .height(Length::Fixed(LIST_HEIGHT))
        .style(scrollable_style(*p));
    column![header, list]
        .spacing(6.0)
        .width(Length::Fixed(width))
        .into()
}
