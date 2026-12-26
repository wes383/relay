use super::*;
use crate::app::{Message, RelayApp, SettingsMenu};
use crate::theme::{self, Palette};
use crate::ui::overlay::{
    AnchorAlign, SelectConfig, SelectEvents, SelectOption, SelectVariant, select,
};
use iced::alignment::Vertical;
use iced::widget::{Row, column, container, space, text};
use iced::{Element, Length, Padding};

pub(in crate::ui::workspace::settings) fn setting_row<'a>(
    label: &'a str,
    control: Element<'a, Message>,
    row_padding_x: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let label = container(
        text(label)
            .size(13.0)
            .font(theme::font(iced::font::Weight::Medium))
            .color(p.ink.c950),
    )
    .width(Length::Fill)
    .clip(true);
    let row = Row::with_children(vec![label.into(), control])
        .spacing(12.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);
    container(row)
        .width(Length::Fill)
        .padding(Padding {
            top: ROW_PADDING_Y,
            bottom: ROW_PADDING_Y,
            left: row_padding_x,
            right: row_padding_x,
        })
        .into()
}

pub(in crate::ui::workspace::settings) fn divider<'a>(p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(palette.line_subtle)),
            ..Default::default()
        })
        .into()
}

pub(in crate::ui::workspace::settings) fn settings_select<'a, T: Clone + PartialEq + 'a>(
    app: &RelayApp,
    menu: SettingsMenu,
    options: Vec<SelectOption<'a, T>>,
    selected: &T,
    on_select: impl Fn(T) -> Message + 'a,
    select_width: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let open = app.settings_menu() == Some(menu);
    let config = SelectConfig::new(
        open,
        SelectEvents {
            on_open: Message::SettingsMenuOpen(menu),
            on_dismiss: Message::SettingsMenuClose,
        },
        Length::Fixed(select_width),
        select_width,
    )
    .align(AnchorAlign::End)
    .variant(SelectVariant::Settings)
    .highlighted(app.menu_highlight(crate::app::MenuScope::SettingsSelect(menu)));
    select("", options, Some(selected), config, on_select, p)
}

pub(in crate::ui::workspace::settings) fn mobile_header<'a>(
    m: &'static crate::strings::Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let bar = container(
        text(m.settings.title)
            .size(13.0)
            .font(theme::font(iced::font::Weight::Medium))
            .color(p.ink.c950),
    )
    .width(Length::Fill)
    .height(Length::Fixed(MOBILE_HEADER_HEIGHT))
    .padding(Padding {
        top: 0.0,
        right: 8.0,
        bottom: 0.0,
        left: 16.0,
    })
    .align_y(Vertical::Center);
    column![bar, divider(p)]
        .width(Length::Fill)
        .height(Length::Shrink)
        .into()
}
