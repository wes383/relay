//! Sidebar header rows: brand/top actions and the expanded New Task button.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::sidebar_style::icon_button;
use crate::app::Message;
use crate::strings::{APP_NAME, Messages};
use crate::theme::{self, Palette};
use crate::ui::controls::tooltip_with_shortcut;
use crate::ui::icons::{Icon, icon_inherit};

pub(super) fn top_actions<'a>(
    m: &'static Messages,
    p: &Palette,
    sheet: bool,
) -> Element<'a, Message> {
    let settings = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::Settings, 14.0, 1.9),
            28.0,
            8.0,
            p.ink.c200,
            p.ink.c700,
            p.ink.c950,
            Message::OpenSettings,
        ),
        m.settings.title,
        None,
        iced::widget::tooltip::Position::Bottom,
        p,
    );
    let search = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::Search, 14.0, 1.9),
            28.0,
            8.0,
            p.ink.c200,
            p.ink.c700,
            p.ink.c950,
            Message::CommandPaletteOpen,
        ),
        m.sidebar.search,
        Some("Ctrl K"),
        iced::widget::tooltip::Position::Bottom,
        p,
    );
    let collapse = tooltip_with_shortcut(
        icon_button(
            icon_inherit(Icon::PanelLeft, 14.0, 1.9),
            28.0,
            8.0,
            p.ink.c200,
            p.ink.c700,
            p.ink.c950,
            Message::ToggleSidebar,
        ),
        m.sidebar.collapse,
        None,
        iced::widget::tooltip::Position::Bottom,
        p,
    );
    let mut actions: Vec<Element<'a, Message>> = vec![
        text(APP_NAME)
            .size(17.0)
            .font(theme::brand_font())
            .color(p.ink.c950)
            .into(),
        space().width(Length::Fill).into(),
        settings,
        search,
    ];
    if !sheet {
        actions.push(collapse);
    }
    container(
        row(actions)
            .spacing(2.0)
            .width(Length::Fill)
            .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(48.0)
    .padding(Padding {
        left: 16.0,
        right: 10.0,
        ..Padding::ZERO
    })
    .align_y(Vertical::Center)
    .into()
}

pub(super) fn new_task_button<'a>(
    m: &'static Messages,
    p: &Palette,
    sheet: bool,
) -> Element<'a, Message> {
    let palette = *p;
    let content = container(
        row![
            icon_inherit(Icon::SquarePen, 14.0, 1.9),
            text(m.common.new_task)
                .size(12.0)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c900),
            space().width(Length::Fill),
            new_task_kbd("C", p),
        ]
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        left: 10.0,
        right: 10.0,
        ..Padding::ZERO
    })
    .center_y(Length::Fill);
    container(
        iced_button(content)
            .width(Length::Fill)
            .height(Length::Fixed(36.0))
            .padding(0)
            .on_press(Message::StartNewTask)
            .style(move |_, status| {
                let hovered = matches!(
                    status,
                    iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
                );
                iced::widget::button::Style {
                    background: hovered.then_some(Background::Color(palette.ink.c200)),
                    text_color: if hovered {
                        palette.ink.c850
                    } else {
                        palette.ink.c700
                    },
                    border: Border::default()
                        .color(palette.ink.c300)
                        .width(1.0)
                        .rounded(10.0),
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            }),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 4.0,
        bottom: if sheet { 8.0 } else { 0.0 },
        left: 10.0,
        right: 10.0,
    })
    .into()
}

fn new_task_kbd<'a, Message: 'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(
        text(label)
            .size(9.0)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700),
    )
    .width(Length::Fixed(19.0))
    .height(Length::Fixed(18.0))
    .padding(Padding::from([0, 6]))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(move |_| container::Style {
        text_color: Some(palette.ink.c700),
        background: Some(Background::Color(palette.white)),
        border: Border::default()
            .color(palette.ink.c250)
            .width(1.0)
            .rounded(6.0),
        ..Default::default()
    })
    .into()
}
