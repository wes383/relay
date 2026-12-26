//! Group/sort toolbar trigger button shared by the dropdown menus.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, text};
use iced::{Background, Border, Element, Length, Padding};

use crate::app::{Message, ToolbarMenu};
use crate::logic::animation::ChevronRotation;
use crate::theme::{self, Palette};
use crate::ui::controls::rotating_chevron;
use crate::ui::icons::{Icon, icon};

pub(super) fn trigger_button<'a>(
    icon_kind: Icon,
    menu: ToolbarMenu,
    label: String,
    wide: bool,
    open: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut parts: Vec<Element<'a, Message>> = vec![icon(icon_kind, 13.0, palette.ink.c750)];
    if wide {
        parts.push(
            text(label)
                .size(11.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c750)
                .wrapping(iced::widget::text::Wrapping::None)
                .into(),
        );
        parts.push(rotating_chevron(
            12.0,
            palette.ink.c500,
            2.0,
            open,
            ChevronRotation::Dropdown,
        ));
    }
    let content = row(parts).spacing(6.0).align_y(Vertical::Center);
    iced_button(container(content).center_y(Length::Fill))
        .height(Length::Fixed(28.0))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 8.0,
            right: 8.0,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c150)),
                text_color: palette.ink.c750,
                border: Border::default().rounded(9.0),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::ToggleToolbarMenu(menu))
        .into()
}
