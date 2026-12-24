//! Progress bar wrapper.

use iced::widget::progress_bar;
use iced::{Element, Length};

use super::style::progress_style;
use crate::theme::Palette;

pub fn progress<'a, Message: Clone + 'a>(value: f32, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    progress_bar(0.0..=100.0, value.clamp(0.0, 100.0))
        .length(Length::Fill)
        .girth(Length::Fixed(8.0))
        .style(move |theme| progress_style(palette)(theme))
        .into()
}
