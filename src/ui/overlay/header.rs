//! Shared title and description block used by dialogs and sheets.

use iced::font::Weight;
use iced::widget::{column, text};
use iced::{Element, Length};

use crate::theme::{self, FONT_BASE, FONT_SM, Palette, SPACE_2};

pub(crate) fn title_block<'a, Message: 'a>(
    title: &'a str,
    description: Option<&str>,
    p: &Palette,
) -> Element<'a, Message> {
    let heading = text(title)
        .size(FONT_BASE)
        .font(theme::font(Weight::Medium))
        .color(p.popover_foreground);
    match description {
        Some(description) => {
            let detail = text(description.to_owned())
                .size(FONT_SM)
                .font(theme::font(Weight::Normal))
                .color(p.muted_foreground);
            column![heading, detail]
                .spacing(SPACE_2)
                .width(Length::Fill)
                .into()
        }
        None => heading.into(),
    }
}
