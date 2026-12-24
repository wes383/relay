//! Icon action and Windows 11-style caption buttons for the custom title bar.

use std::sync::LazyLock;

use iced::alignment::Vertical;
use iced::widget::button as iced_button;
use iced::widget::svg::{self, Handle, Svg};
use iced::widget::{container, row, tooltip::Position};
use iced::{Background, Border, Color, Element, Length};

use super::sidebar_style::icon_button;
use crate::app::{Message, RelayApp};
use crate::logic::titlebar::TITLEBAR_HEIGHT;
use crate::strings::Messages;
use crate::theme::Palette;
use crate::ui::controls::{tooltip, tooltip_with_shortcut};
use crate::ui::icons::{Icon, icon_inherit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WindowControlKind {
    Minimize,
    Maximize,
    Close,
}

const CAPTION_WIDTH: f32 = 46.0;
const GLYPH_SIZE: f32 = 10.0;

// Outlines extracted from Segoe Fluent Icons (SegoeIcons.ttf: E921, E922, E923, E8BB).
const MINIMIZE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M0.797 8.801Q0.633 8.801 0.488 8.738Q0.344 8.676 0.234 8.566Q0.125 8.457 0.062 8.312Q0 8.168 0 8.004Q0 7.84 0.062 7.695Q0.125 7.551 0.234 7.438Q0.344 7.324 0.488 7.262Q0.633 7.199 0.797 7.199L15.203 7.199Q15.367 7.199 15.512 7.262Q15.656 7.324 15.766 7.438Q15.875 7.551 15.938 7.695Q16 7.84 16 8.004Q16 8.168 15.938 8.312Q15.875 8.457 15.766 8.566Q15.656 8.676 15.512 8.738Q15.367 8.801 15.203 8.801L0.797 8.801Z" fill="currentColor" fill-rule="evenodd"/></svg>"#;
const MAXIMIZE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M2.359 16Q1.891 16 1.461 15.809Q1.031 15.617 0.707 15.293Q0.383 14.969 0.191 14.539Q0 14.109 0 13.641L0 2.359Q0 1.891 0.191 1.461Q0.383 1.031 0.707 0.707Q1.031 0.383 1.461 0.191Q1.891 0 2.359 0L13.641 0Q14.109 0 14.539 0.191Q14.969 0.383 15.293 0.707Q15.617 1.031 15.809 1.461Q16 1.891 16 2.359L16 13.641Q16 14.109 15.809 14.539Q15.617 14.969 15.293 15.293Q14.969 15.617 14.539 15.809Q14.109 16 13.641 16L2.359 16ZM13.602 14.398Q13.766 14.398 13.91 14.336Q14.055 14.273 14.164 14.164Q14.273 14.055 14.336 13.91Q14.398 13.766 14.398 13.602L14.398 2.398Q14.398 2.234 14.336 2.09Q14.273 1.945 14.164 1.836Q14.055 1.727 13.91 1.664Q13.766 1.602 13.602 1.602L2.398 1.602Q2.234 1.602 2.09 1.664Q1.945 1.727 1.836 1.836Q1.727 1.945 1.664 2.09Q1.602 2.234 1.602 2.398L1.602 13.602Q1.602 13.766 1.664 13.91Q1.727 14.055 1.836 14.164Q1.945 14.273 2.09 14.336Q2.234 14.398 2.398 14.398L13.602 14.398Z" fill="currentColor" fill-rule="evenodd"/></svg>"#;
const RESTORE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M14.398 4.742Q14.398 4.094 14.141 3.52Q13.883 2.945 13.441 2.52Q13 2.094 12.418 1.848Q11.836 1.602 11.195 1.602L3.336 1.602Q3.461 1.242 3.688 0.945Q3.914 0.648 4.211 0.438Q4.508 0.227 4.863 0.113Q5.219 0 5.602 0L11.195 0Q12.188 0 13.062 0.379Q13.938 0.758 14.59 1.406Q15.242 2.055 15.621 2.93Q16 3.805 16 4.797L16 10.398Q16 10.781 15.887 11.137Q15.773 11.492 15.562 11.789Q15.352 12.086 15.055 12.312Q14.758 12.539 14.398 12.664L14.398 4.742ZM2.359 16Q1.891 16 1.461 15.809Q1.031 15.617 0.707 15.293Q0.383 14.969 0.191 14.539Q0 14.109 0 13.641L0 5.562Q0 5.086 0.191 4.66Q0.383 4.234 0.707 3.91Q1.031 3.586 1.457 3.395Q1.883 3.203 2.359 3.203L10.438 3.203Q10.914 3.203 11.344 3.395Q11.773 3.586 12.094 3.906Q12.414 4.227 12.605 4.656Q12.797 5.086 12.797 5.562L12.797 13.641Q12.797 14.117 12.605 14.543Q12.414 14.969 12.09 15.293Q11.766 15.617 11.34 15.809Q10.914 16 10.438 16L2.359 16ZM10.398 14.398Q10.562 14.398 10.707 14.336Q10.852 14.273 10.965 14.164Q11.078 14.055 11.141 13.91Q11.203 13.766 11.203 13.602L11.203 5.602Q11.203 5.438 11.141 5.289Q11.078 5.141 10.969 5.031Q10.859 4.922 10.711 4.859Q10.562 4.797 10.398 4.797L2.398 4.797Q2.234 4.797 2.09 4.859Q1.945 4.922 1.836 5.035Q1.727 5.148 1.664 5.293Q1.602 5.438 1.602 5.602L1.602 13.602Q1.602 13.766 1.664 13.91Q1.727 14.055 1.836 14.164Q1.945 14.273 2.09 14.336Q2.234 14.398 2.398 14.398L10.398 14.398Z" fill="currentColor" fill-rule="evenodd"/></svg>"#;
const CLOSE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M8 9.133L1.367 15.766Q1.133 16 0.805 16Q0.461 16 0.23 15.77Q0 15.539 0 15.195Q0 14.867 0.234 14.633L6.867 8L0.234 1.367Q0 1.133 0 0.797Q0 0.633 0.062 0.484Q0.125 0.336 0.234 0.23Q0.344 0.125 0.492 0.062Q0.641 0 0.805 0Q1.133 0 1.367 0.234L8 6.867L14.633 0.234Q14.867 0 15.203 0Q15.367 0 15.512 0.062Q15.656 0.125 15.766 0.234Q15.875 0.344 15.938 0.488Q16 0.633 16 0.797Q16 1.133 15.766 1.367L9.133 8L15.766 14.633Q16 14.867 16 15.195Q16 15.359 15.938 15.508Q15.875 15.656 15.77 15.766Q15.664 15.875 15.516 15.938Q15.367 16 15.203 16Q14.867 16 14.633 15.766L8 9.133Z" fill="currentColor" fill-rule="evenodd"/></svg>"#;

static MINIMIZE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(MINIMIZE_SVG));
static MAXIMIZE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(MAXIMIZE_SVG));
static RESTORE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(RESTORE_SVG));
static CLOSE_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_memory(CLOSE_SVG));

pub(super) fn icon_action<'a>(
    icon: Icon,
    tip: &'static str,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    icon_action_with_shortcut(icon, tip, None, message, p)
}

fn icon_action_with_shortcut<'a>(
    icon: Icon,
    tip: &'static str,
    shortcut: Option<&'static str>,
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
        shortcut,
        Position::Bottom,
        p,
    )
}

pub(super) fn left_action_icons<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let search_message = if app.command_palette().is_some() {
        Message::CommandPaletteClose
    } else {
        Message::CommandPaletteOpen
    };
    row![
        icon_action_with_shortcut(
            Icon::SquarePen,
            m.common.new_task,
            Some("C"),
            Message::StartNewTask,
            p,
        ),
        icon_action_with_shortcut(
            Icon::Search,
            m.sidebar.search,
            Some("Ctrl K"),
            search_message,
            p
        ),
        icon_action(Icon::Settings, m.settings.title, Message::OpenSettings, p),
    ]
    .spacing(2.0)
    .align_y(Vertical::Center)
    .into()
}

fn chrome_glyph(handle: &Handle) -> Element<'static, Message> {
    Svg::new(handle.clone())
        .width(GLYPH_SIZE)
        .height(GLYPH_SIZE)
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
            chrome_glyph(&MINIMIZE_HANDLE),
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
                chrome_glyph(&MAXIMIZE_HANDLE)
            };
            (glyph, tip, Message::WindowToggleMaximize)
        }
        WindowControlKind::Close => (
            chrome_glyph(&CLOSE_HANDLE),
            m.topbar.window_close,
            Message::CloseRequested,
        ),
    };
    let body = container(glyph).center(Length::Fill);
    let button = iced_button(body)
        .width(Length::Fixed(CAPTION_WIDTH))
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
                    (Color::TRANSPARENT, palette.ink.c900)
                }
            } else if pressed {
                (
                    Color {
                        a: 0.04,
                        ..palette.ink.c950
                    },
                    palette.ink.c850,
                )
            } else if hovered {
                (
                    Color {
                        a: 0.06,
                        ..palette.ink.c950
                    },
                    palette.ink.c950,
                )
            } else {
                (Color::TRANSPARENT, palette.ink.c900)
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
