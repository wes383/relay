//! Composite time input: formatted trigger plus anchored hour/minute picker columns.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row};
use iced::{Element, Length, Padding};

use super::field::date_picker_popup;
use super::style::time_trigger_style;
use super::time_picker_panel::time_picker_panel;
use crate::app::Message;
use crate::logic::i18n::Locale;
use crate::logic::time_format::{
    TimeFormatPreference, format_time_value, time_picker_selected_indices,
};
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};

#[derive(Debug, Clone, Copy)]
pub struct TimePickerIds {
    pub hour: &'static str,
    pub minute: &'static str,
    pub period: &'static str,
}

pub const TASK_DIALOG_DUE_TIME_IDS: TimePickerIds = TimePickerIds {
    hour: "task-dialog-due-time-hour",
    minute: "task-dialog-due-time-minute",
    period: "task-dialog-due-time-period",
};
pub const INSPECTOR_DUE_TIME_IDS: TimePickerIds = TimePickerIds {
    hour: "inspector-due-time-hour",
    minute: "inspector-due-time-minute",
    period: "inspector-due-time-period",
};
pub const INSPECTOR_COMPLETED_TIME_IDS: TimePickerIds = TimePickerIds {
    hour: "inspector-completed-time-hour",
    minute: "inspector-completed-time-minute",
    period: "inspector-completed-time-period",
};

pub(super) const OPTION_HEIGHT: f32 = 28.0;
pub(super) const OPTION_GAP: f32 = 2.0;
pub(super) const LIST_HEIGHT: f32 = 208.0;

/// Scroll offsets that center the selected hour/minute/period columns in the picker.
pub fn time_picker_scroll_offsets(value: &str, format: TimeFormatPreference) -> (f32, f32, f32) {
    let (hour, minute, period) = time_picker_selected_indices(value, format);
    let hour_count = if format == TimeFormatPreference::H12 {
        12
    } else {
        24
    };
    (
        column_offset(hour, hour_count),
        column_offset(minute, 60),
        column_offset(period, 2),
    )
}

fn column_offset(index: Option<usize>, count: usize) -> f32 {
    let Some(index) = index else {
        return 0.0;
    };
    let content = count as f32 * OPTION_HEIGHT + (count as f32 - 1.0).max(0.0) * OPTION_GAP;
    let max = (content - LIST_HEIGHT).max(0.0);
    let centered =
        index as f32 * (OPTION_HEIGHT + OPTION_GAP) - (LIST_HEIGHT - OPTION_HEIGHT) / 2.0;
    centered.clamp(0.0, max)
}

pub struct TimeInputProps<'a> {
    pub placeholder: &'a str,
    pub value: &'a str,
    pub enabled: bool,
    pub compact: bool,
    pub open: bool,
    pub locale: Locale,
    pub time_format: TimeFormatPreference,
    pub ids: TimePickerIds,
    pub on_change: fn(String) -> Message,
    pub on_toggle: Message,
    pub on_close: Message,
}

pub fn time_input<'a>(props: TimeInputProps<'a>, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let trimmed = props.value.trim();
    let formatted = format_time_value(
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        },
        props.locale,
        props.time_format,
    );
    let empty = formatted.trim().is_empty();
    let idle_color = if props.compact {
        palette.muted_foreground
    } else {
        palette.ink.c700
    };
    let base_color = if empty { idle_color } else { palette.ink.c950 };
    let text_color = if props.enabled {
        base_color
    } else {
        theme::scale_alpha(base_color, 0.45)
    };
    let icon_color = if props.enabled {
        palette.ink.c500
    } else {
        theme::scale_alpha(palette.ink.c500, 0.45)
    };
    let content = if empty {
        props.placeholder.to_string()
    } else {
        formatted
    };
    let horizontal = if props.compact { 8.0 } else { 10.0 };
    let font_size = if props.compact { 12.0 } else { 12.5 };
    let body = container(
        row![
            icon(Icon::Clock, 14.0, icon_color),
            container(ellipsis_text(
                content,
                font_size,
                theme::font(Weight::Normal),
                text_color,
            ))
            .width(Length::Fill),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        top: 0.0,
        right: horizontal,
        bottom: 0.0,
        left: horizontal,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(Vertical::Center);
    let trigger: Element<'a, Message> = iced_button(body)
        .width(Length::Fill)
        .height(Length::Fixed(if props.compact { 32.0 } else { 36.0 }))
        .padding(0)
        .style(time_trigger_style(
            palette,
            props.open,
            props.enabled,
            props.compact,
        ))
        .on_press_maybe(props.enabled.then_some(props.on_toggle))
        .into();
    let open = props.open;
    let on_close = props.on_close.clone();
    let popup_value = props.value;
    let popup_format = props.time_format;
    let popup_locale = props.locale;
    let popup_ids = props.ids;
    let popup_on_change = props.on_change;
    date_picker_popup(
        trigger,
        move |popup_p: &Palette| {
            time_picker_panel(
                popup_value,
                popup_format,
                popup_locale,
                popup_ids,
                popup_on_change,
                popup_p,
            )
        },
        open,
        on_close,
        p,
    )
}
