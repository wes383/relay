//! Sidebar header rows: brand/top actions (mobile sheet) and the New Task row.

use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{button as iced_button, container, row, space, text};
use iced::{Background, Border, Element, Length, Padding};

use super::sidebar_style::icon_button;
use crate::app::Message;
use crate::strings::{APP_NAME, Messages};
use crate::theme::{self, Palette};
use crate::ui::controls::{measure_width, tooltip_with_shortcut};
use crate::ui::icons::{Icon, icon_inherit};

const ACTION_ICON_SIZE: f32 = 28.0;
const ACTION_ICON_PADDING: f32 = 8.0;
const NEW_TASK_ICON: f32 = 14.0;
const NEW_TASK_ICON_GAP: f32 = 8.0;
const NEW_TASK_BUTTON_INSET: f32 = 20.0;
const NEW_TASK_ROW_INSET: f32 = 20.0;
const NEW_TASK_ACTION_GROUP: f32 = ACTION_ICON_SIZE * 2.0 + 2.0;
const NEW_TASK_ROW_GAP: f32 = 8.0;
const KBD_PAD: f32 = 9.0;
/// Minimum gap kept between the label and the shortcut pill before the pill
/// is dropped entirely.
const NEW_TASK_PILL_MIN_GAP: f32 = 4.0;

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
pub(super) fn new_task_row<'a>(
    m: &'static Messages,
    p: &Palette,
    sidebar_width: f32,
) -> Element<'a, Message> {
    let button_width =
        sidebar_width - NEW_TASK_ROW_INSET - NEW_TASK_ACTION_GROUP - NEW_TASK_ROW_GAP;
    container(
        row![
            new_task_button(m, p, Some(button_width)),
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

pub(super) fn new_task_button<'a>(
    m: &'static Messages,
    p: &Palette,
    button_width: Option<f32>,
) -> Element<'a, Message> {
    let palette = *p;
    let label_width = measure_width(m.common.new_task, 12.0, theme::font(Weight::Medium));
    let glyph_width = measure_width("C", 9.0, theme::font(Weight::Medium));
    let show_kbd = button_width
        .map(|width| {
            let inner = width - NEW_TASK_BUTTON_INSET;
            pill_gap(inner, label_width, glyph_width).is_some()
        })
        .unwrap_or(true);
    let mut parts: Vec<Element<'a, Message>> = vec![
        icon_inherit(Icon::SquarePen, NEW_TASK_ICON, 1.9),
        space().width(Length::Fixed(NEW_TASK_ICON_GAP)).into(),
        text(m.common.new_task)
            .size(12.0)
            .font(theme::font(Weight::Medium))
            .color(palette.ink.c900)
            .wrapping(iced::widget::text::Wrapping::None)
            .into(),
        space().width(Length::Fill).into(),
    ];
    if show_kbd {
        parts.push(new_task_kbd("C", p));
    }
    let content = container(
        row(parts)
            .spacing(0.0)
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

/// Flexible gap between the label and the shortcut pill. The pill keeps its
/// full 9 px horizontal padding; when the sidebar narrows this gap shrinks
/// first, and once it would drop below the minimum the pill is hidden.
fn pill_gap(inner_width: f32, label_width: f32, glyph_width: f32) -> Option<f32> {
    let pill_width = glyph_width + KBD_PAD * 2.0;
    let fixed = NEW_TASK_ICON + NEW_TASK_ICON_GAP + label_width + pill_width;
    let gap = inner_width - fixed;
    (gap >= NEW_TASK_PILL_MIN_GAP).then_some(gap)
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
        left: KBD_PAD,
        right: KBD_PAD,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_pill_gap_shrinks_first_and_hides_when_too_narrow() {
        let zh_label = 48.0;
        let glyph = 6.4;
        let wide = pill_gap(118.0, zh_label, glyph).expect("default width shows pill");
        let narrow = pill_gap(102.0, zh_label, glyph).expect("minimum sidebar still fits pill");
        assert!(narrow < wide);
        assert!(narrow >= NEW_TASK_PILL_MIN_GAP);
        assert!(pill_gap(90.0, zh_label, glyph).is_none());
    }
}
