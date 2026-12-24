//! Icon action and window control buttons for the custom title bar.

use std::sync::LazyLock;

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::button as iced_button;
use iced::widget::svg::{self, Handle, Svg};
use iced::widget::{container, row, space, text, tooltip::Position};
use iced::{Background, Border, Color, Element, Length, Padding};

use super::sidebar_style::icon_button;
use crate::app::{Message, RelayApp};
use crate::logic::titlebar::{SEARCH_PILL_WIDTH, TITLEBAR_HEIGHT};
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{tooltip, tooltip_with_shortcut};
use crate::ui::icons::{Icon, icon_inherit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WindowControlKind {
    Minimize,
    Maximize,
    Close,
}

const MINUS_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>"#;
const SQUARE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="1.5"/></svg>"#;
const RESTORE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8V5.5A1.5 1.5 0 0 1 5.5 4H18.5A1.5 1.5 0 0 1 20 5.5V15.5A1.5 1.5 0 0 1 18.5 17H16"/><rect x="4" y="8" width="12" height="12" rx="1.5"/></svg>"#;

static MINUS_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(MINUS_SVG));
static SQUARE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(SQUARE_SVG));
static RESTORE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(RESTORE_SVG));

pub(super) fn icon_action<'a>(
    icon: Icon,
    tip: &'static str,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    tooltip_with_shortcut(
        icon_button(
            icon_inherit(icon, 14.0, 1.9),
            28.0,
            7.0,
            p.ink.c200,
            p.ink.c700,
            p.ink.c950,
            message,
        ),
        tip,
        None,
        Position::Bottom,
        p,
    )
}

fn chrome_glyph(handle: &Handle) -> Element<'static, Message> {
    Svg::new(handle.clone())
        .width(14.0)
        .height(14.0)
        .style(|_, _| svg::Style { color: None })
        .into()
}

pub(super) fn window_control_button<'a>(
    kind: WindowControlKind,
    maximized: bool,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let close = kind == WindowControlKind::Close;
    let (glyph, tip, message) = match kind {
        WindowControlKind::Minimize => (
            chrome_glyph(&MINUS_HANDLE),
            m.topbar.window_minimize,
            Message::WindowMinimize,
        ),
        WindowControlKind::Maximize => {
            let tip = if maximized {
                m.topbar.window_restore
            } else {
                m.topbar.window_maximize
            };
            let glyph = if maximized {
                chrome_glyph(&RESTORE_HANDLE)
            } else {
                chrome_glyph(&SQUARE_HANDLE)
            };
            (glyph, tip, Message::WindowToggleMaximize)
        }
        WindowControlKind::Close => (
            icon_inherit(Icon::X, 14.0, 1.7),
            m.topbar.window_close,
            Message::CloseRequested,
        ),
    };
    let body = container(glyph).center(Length::Fill);
    let button = iced_button(body)
        .width(Length::Fixed(42.0))
        .height(Length::Fixed(TITLEBAR_HEIGHT - 1.0))
        .padding(0)
        .on_press(message)
        .style(move |_, status| {
            let pressed = matches!(status, iced_button::Status::Pressed);
            let hovered = pressed || matches!(status, iced_button::Status::Hovered);
            let (background, text_color) = if close {
                if pressed {
                    (palette.danger_solid_hover, palette.danger_foreground)
                } else if hovered {
                    (palette.danger_solid, palette.danger_foreground)
                } else {
                    (Color::TRANSPARENT, palette.ink.c700)
                }
            } else if hovered {
                (palette.ink.c200, palette.ink.c950)
            } else {
                (Color::TRANSPARENT, palette.ink.c700)
            };
            let background = if background.a == 0.0 {
                None
            } else {
                Some(Background::Color(background))
            };
            iced_button::Style {
                background,
                text_color,
                border: Border::default(),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        });

    tooltip(button, tip, Position::Bottom, p)
}

pub(super) fn search_pill<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let on_press = if app.command_palette().is_some() {
        Message::CommandPaletteClose
    } else {
        Message::CommandPaletteOpen
    };
    let content = container(
        row![
            icon_inherit(Icon::Search, 13.0, 1.8),
            text(m.workspace.search_title)
                .size(12.0)
                .font(theme::font(Weight::Normal)),
            space().width(Length::Fill),
            kbd_hint("Ctrl K", &palette),
        ]
        .spacing(7.0)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        left: 10.0,
        right: 8.0,
        ..Padding::ZERO
    })
    .center_y(Length::Fill);

    iced_button(content)
        .width(Length::Fixed(SEARCH_PILL_WIDTH))
        .height(Length::Fixed(26.0))
        .padding(0)
        .on_press(on_press)
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            iced_button::Style {
                background: Some(Background::Color(palette.background)),
                text_color: if hovered {
                    palette.ink.c900
                } else {
                    palette.ink.c600
                },
                border: Border::default()
                    .color(if hovered {
                        palette.ink.c400
                    } else {
                        palette.ink.c250
                    })
                    .width(1.0)
                    .rounded(theme::RADIUS_MD),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        })
        .into()
}

fn kbd_hint<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    container(
        text(label)
            .size(9.5)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c600),
    )
    .height(Length::Fixed(17.0))
    .padding(Padding {
        left: 5.0,
        right: 5.0,
        ..Padding::ZERO
    })
    .center_y(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(palette.ink.c50)),
        border: Border::default()
            .color(palette.ink.c200)
            .width(1.0)
            .rounded(theme::RADIUS_KBD),
        ..Default::default()
    })
    .into()
}
