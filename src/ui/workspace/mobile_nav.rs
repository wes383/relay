//! Mobile navigation sheet shown from the Narrow topbar hamburger button.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, opaque, row, space, stack};
use iced::{Background, Element, Length, Vector};

use super::sidebar::sidebar_sheet;
use super::sidebar_style::mobile_action_button;
use crate::app::{Message, RelayApp};
use crate::logic::animation::sheet_slide_offset;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::{tooltip, translate};
use crate::ui::icons::{Icon, icon};
use crate::ui::overlay::backdrop_with_opacity;

const SHEET_WIDTH: f32 = 280.0;
const SHEET_MAX_VIEWPORT_RATIO: f32 = 0.82;
const CLOSE_ROW_HEIGHT: f32 = 56.0;
const CLOSE_BUTTON_SIZE: f32 = 36.0;
const CLOSE_BUTTON_RADIUS: f32 = 11.0;

pub(super) fn mobile_nav_layer<'a>(app: &'a RelayApp, p: &Palette) -> Option<Element<'a, Message>> {
    if !app.mobile_nav_open()
        && app.mobile_nav_progress() <= 0.001
        && app.mobile_nav_backdrop() <= 0.001
    {
        return None;
    }
    let palette = *p;
    let m = messages(app.settings.locale);
    let sheet_width = SHEET_WIDTH.min(app.window_width() * SHEET_MAX_VIEWPORT_RATIO);

    let close_button = mobile_action_button(
        icon(Icon::X, 18.0, p.ink.c700),
        CLOSE_BUTTON_SIZE,
        CLOSE_BUTTON_RADIUS,
        p.ink.c700,
        p.ink.c150,
        p.ink.c200,
        Message::MobileNavClose,
    );
    let close = tooltip(
        close_button,
        m.workspace.close_nav,
        iced::widget::tooltip::Position::Bottom,
        p,
    );
    let close_row = container(close)
        .width(Length::Fill)
        .height(Length::Fixed(CLOSE_ROW_HEIGHT))
        .padding(iced::Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 8.0,
        })
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center);

    let body = container(sidebar_sheet(app, p))
        .width(Length::Fill)
        .height(Length::Fill);
    let content = column![close_row, body]
        .width(Length::Fill)
        .height(Length::Fill);
    let divider = container(space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.ink.c200)),
            ..Default::default()
        });
    let panel = container(
        row![content, divider]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fixed(sheet_width))
    .height(Length::Fill)
    .style(move |_| container::Style {
        text_color: Some(palette.popover_foreground),
        background: Some(Background::Color(palette.background)),
        shadow: crate::theme::shadow::side_sheet(palette.dark),
        ..Default::default()
    });
    let slide_x = sheet_slide_offset(app.mobile_nav_progress(), true, sheet_width);
    let panel = translate(opaque(panel), Vector::new(slide_x, 0.0));
    let outer = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Left)
        .align_y(Vertical::Top);
    Some(
        stack![
            backdrop_with_opacity(Some(Message::MobileNavClose), p, app.mobile_nav_backdrop()),
            outer
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    )
}
