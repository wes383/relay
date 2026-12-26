//! Sidebar header rows: brand/top actions (mobile sheet) and the New Task row.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::sidebar_style::icon_button;
use crate::app::Message;
use crate::strings::{APP_NAME, Messages};
use crate::theme::{self, Palette};
use crate::ui::controls::{ellipsis_text, tooltip_with_shortcut};
use crate::ui::icons::{Icon, icon_inherit};

const ACTION_ICON_SIZE: f32 = 28.0;
const ACTION_ICON_PADDING: f32 = 8.0;

fn action_icon<'a>(
    icon: Icon,
    tip: &'static str,
    shortcut: Option<&'static str>,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    tooltip_with_shortcut(
        icon_button(
            icon_inherit(icon, 14.0, 1.9),
            ACTION_ICON_SIZE,
            ACTION_ICON_PADDING,
            p.ink.c200,
            p.ink.c700,
            p.ink.c950,
            message,
        ),
        tip,
        shortcut,
        iced::widget::tooltip::Position::Bottom,
        p,
    )
}

/// Mobile navigation sheet header: wordmark on the left, Settings and Search
/// on the right.
pub(super) fn top_actions<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    container(
        row![
            text(APP_NAME)
                .size(17.0)
                .font(theme::brand_font())
                .color(p.ink.c950),
            space().width(Length::Fill),
            action_icon(
                Icon::Settings,
                m.settings.title,
                None,
                Message::OpenSettings,
                p,
            ),
            action_icon(
                Icon::Search,
                m.sidebar.search,
                Some("Ctrl K"),
                Message::CommandPaletteOpen,
                p,
            ),
        ]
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

/// Desktop expanded sidebar first row: the New Task button fills the remaining
/// width with Search and Settings icon buttons on its right (same 36 px row).
pub(super) fn new_task_row<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    container(
        row![
            new_task_button(m, p),
            row![
                action_icon(
                    Icon::Search,
                    m.sidebar.search,
                    Some("Ctrl K"),
                    Message::CommandPaletteOpen,
                    p,
                ),
                action_icon(
                    Icon::Settings,
                    m.settings.title,
                    None,
                    Message::OpenSettings,
                    p,
                ),
            ]
            .spacing(2.0)
            .align_y(Vertical::Center),
        ]
        // Keep a visible gap between the button and the icon group so the
        // button ends a little earlier than the icon cluster.
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 4.0,
        left: 10.0,
        right: 10.0,
        ..Padding::ZERO
    })
    .into()
}

pub(super) fn new_task_button<'a>(m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    // The label takes the remaining width and truncates with an ellipsis so
    // the C pill keeps its full width and right padding at the minimum sidebar
    // width instead of overflowing the button's right inset.
    let label = container(ellipsis_text(
        m.common.new_task,
        12.0,
        theme::font(Weight::Medium),
        palette.ink.c900,
    ))
    .width(Length::Fill)
    .clip(true);
    let content = container(
        row![
            icon_inherit(Icon::SquarePen, 14.0, 1.9),
            label,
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
    iced_button(content)
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .padding(0)
        .on_press(Message::QuickAddOpen)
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
    .height(Length::Fixed(18.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 9.0,
        right: 9.0,
    })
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
