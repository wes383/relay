//! Checkbox wrapper with shadcn styling.

use iced::Element;
use iced::font::Weight;
use iced::widget::checkbox as iced_checkbox;

use super::style::checkbox_style;
use crate::theme::{self, CHECKBOX_SIZE, FONT_SM, Palette};

pub fn checkbox_only<'a, Message: Clone + 'a>(
    checked: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_checkbox(checked)
        .size(CHECKBOX_SIZE)
        .on_toggle(on_toggle)
        .style(move |theme, status| checkbox_style(palette)(theme, status))
        .into()
}

pub fn checkbox<'a, Message: Clone + 'a>(
    checked: bool,
    label: &'a str,
    on_toggle: impl Fn(bool) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_checkbox(checked)
        .label(label)
        .size(CHECKBOX_SIZE)
        .spacing(8)
        .text_size(FONT_SM)
        .font(theme::font(Weight::Normal))
        .on_toggle(on_toggle)
        .style(move |theme, status| checkbox_style(palette)(theme, status))
        .into()
}
