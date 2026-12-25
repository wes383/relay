//! Date picker panel with an attached time editor section.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, column, container, row, space, text};
use iced::{Background, Element, Length, Padding};

use super::date_time_panel_width;
use super::panel::{DatePickerPanelProps, date_picker_panel};
use super::style::time_clear_button_style;
use super::time_picker::{TimeInputProps, TimePickerIds, time_input};
use crate::app::Message;
use crate::logic::date_key::parse_date_key;
use crate::logic::i18n::Locale;
use crate::logic::quick_date_options::QuickDateOption;
use crate::logic::time_format::TimeFormatPreference;
use crate::logic::week_start::WeekStart;
use crate::theme::{self, Palette};

pub struct DateTimePanelProps<'a, 'b> {
    pub date: &'b str,
    pub time: &'a str,
    pub today: &'b str,
    pub view_month: &'b str,
    pub min_date: Option<&'b str>,
    pub locale: Locale,
    pub week_start: WeekStart,
    pub quick_dates: &'b [QuickDateOption],
    pub allow_clear_time: bool,
    pub time_format: TimeFormatPreference,
    pub time_ids: TimePickerIds,
    pub time_open: bool,
    pub time_label: &'a str,
    pub clear_time_label: &'b str,
    pub on_date: fn(String) -> Message,
    pub on_quick: Option<fn(String) -> Message>,
    pub on_time: fn(String) -> Message,
    pub on_time_toggle: Message,
    pub on_time_close: Message,
    pub on_prev_month: Message,
    pub on_next_month: Message,
}

fn subtle_divider<'a>(p: &Palette) -> Element<'a, Message> {
    let color = p.line_subtle;
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..Default::default()
        })
        .into()
}

fn clear_time_button<'a>(label: &str, on_press: Message, p: &Palette) -> Element<'a, Message> {
    iced_button(
        container(
            text(label.to_string())
                .size(10.5)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700),
        )
        .height(Length::Fill)
        .align_y(Vertical::Center),
    )
    .height(Length::Fixed(16.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 4.0,
        right: 4.0,
    })
    .style(time_clear_button_style(*p))
    .on_press(on_press)
    .into()
}

pub fn date_time_panel<'a>(props: DateTimePanelProps<'a, '_>, p: &Palette) -> Element<'a, Message> {
    let valid_date = parse_date_key(props.date.trim()).is_some();
    let panel_width = date_time_panel_width(props.locale);
    let date_panel = date_picker_panel(
        DatePickerPanelProps {
            date: props.date,
            today: props.today,
            view_month: props.view_month,
            min_date: props.min_date,
            locale: props.locale,
            week_start: props.week_start,
            quick_dates: props.quick_dates,
            show_clear: false,
            clear_label: "",
            on_date: props.on_date,
            on_quick: props.on_quick,
            on_clear: None,
            on_prev_month: props.on_prev_month.clone(),
            on_next_month: props.on_next_month.clone(),
        },
        p,
    );
    let show_clear = props.allow_clear_time && !props.time.trim().is_empty() && valid_date;
    let mut header_parts: Vec<Element<'a, Message>> = vec![
        text(props.time_label.to_string())
            .size(11.0)
            .font(theme::font(Weight::Normal))
            .color(p.ink.c700)
            .into(),
        space().width(Length::Fill).into(),
    ];
    if show_clear {
        header_parts.push(clear_time_button(
            props.clear_time_label,
            (props.on_time)(String::new()),
            p,
        ));
    }
    let header = row(header_parts)
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .height(Length::Fixed(16.0));
    let input = time_input(
        TimeInputProps {
            placeholder: "--:--",
            value: props.time,
            enabled: valid_date,
            compact: true,
            open: props.time_open,
            locale: props.locale,
            time_format: props.time_format,
            ids: props.time_ids,
            on_change: props.on_time,
            on_toggle: props.on_time_toggle,
            on_close: props.on_time_close,
        },
        p,
        // The enclosing date/time popover already carries the fade palette.
        1.0,
    );
    let time_section = container(column![header, input].spacing(6.0).width(Length::Fill))
        .padding(Padding::from([8, 8]))
        .width(Length::Fill);
    column![date_panel, subtle_divider(p), time_section]
        .width(Length::Fixed(panel_width))
        .into()
}
