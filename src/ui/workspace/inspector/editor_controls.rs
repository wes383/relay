//! Compact text inputs used inside inspector popovers.

use iced::font::Weight;
use iced::widget::{Id, text_input as iced_text_input};
use iced::{Background, Border, Element, Length, Padding};

use crate::theme::{self, Palette};

pub(super) fn compact_input<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    id: Option<Id>,
    on_submit: Option<Message>,
    width: Length,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let background = if palette.dark {
        theme::mix(palette.background, palette.input, 0.3)
    } else {
        palette.background
    };
    let mut widget = iced_text_input(placeholder, value)
        .padding(Padding::from([6, 8]))
        .size(12.0)
        .font(theme::font(Weight::Normal))
        .width(width)
        .on_input(on_input)
        .style(move |_, status| {
            let border_color = match status {
                iced_text_input::Status::Focused { .. } => palette.ink.c500,
                iced_text_input::Status::Hovered => palette.ink.c400,
                iced_text_input::Status::Active | iced_text_input::Status::Disabled => {
                    palette.ink.c250
                }
            };
            iced_text_input::Style {
                background: Background::Color(background),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                icon: palette.muted_foreground,
                placeholder: palette.muted_foreground,
                value: palette.ink.c950,
                selection: palette.selection,
            }
        });
    if let Some(id) = id {
        widget = widget.id(id);
    }
    if let Some(message) = on_submit {
        widget = widget.on_submit(message);
    }
    widget.into()
}
