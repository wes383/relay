//! Trigger field and anchored popup wrapper for date/time pickers.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row};
use iced::{Element, Length, Padding};

use super::style::{date_panel_style, field_trigger_style};
use crate::app::Message;
use crate::logic::animation::{POPOVER_CLOSE_DURATION, POPOVER_DURATION};
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::{AnchorAlign, Anchored};

const FIELD_HEIGHT: f32 = 36.0;

/// Bordered button that opens a date picker popup.
pub fn date_field_trigger<'a>(
    label: &str,
    placeholder: &str,
    open: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let empty = label.trim().is_empty();
    let content = if empty {
        placeholder.to_string()
    } else {
        label.to_string()
    };
    let color = if empty {
        palette.ink.c700
    } else {
        palette.ink.c950
    };
    let body = container(
        row![
            icon(Icon::CalendarDays, 14.0, palette.ink.c500),
            container(ellipsis_text(
                content,
                12.5,
                theme::font(Weight::Normal),
                color,
            ))
            .width(Length::Fill),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        top: 0.0,
        right: 10.0,
        bottom: 0.0,
        left: 10.0,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(Vertical::Center);
    iced_button(body)
        .width(Length::Fill)
        .height(Length::Fixed(FIELD_HEIGHT))
        .padding(0)
        .style(field_trigger_style(palette, open))
        .on_press(on_press)
        .into()
}

/// Anchors a picker panel below its trigger (or above when space is tight).
pub fn date_picker_popup<'a>(
    trigger: impl Into<Element<'a, Message>>,
    panel: impl Into<Element<'a, Message>>,
    open: bool,
    on_dismiss: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let popup = container(panel).padding(0).style(date_panel_style(palette));
    Anchored::new(trigger, popup, open, Some(on_dismiss))
        .align(AnchorAlign::Start)
        .gap(6.0)
        .duration(POPOVER_DURATION)
        .close_duration(POPOVER_CLOSE_DURATION)
        .into()
}
