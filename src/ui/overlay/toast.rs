//! Bottom-right toast stack with optional action (undo) and manual close.

use std::time::Instant;

use iced::alignment::{Horizontal, Vertical};
use iced::border::Border;
use iced::font::Weight;
use iced::widget::{Column, Row, button as iced_button, container, opaque, space, text};
use iced::{Background, Element, Length, Padding, Shadow};

use crate::logic::animation::{Curve, TOAST_EXIT_DURATION, TOAST_MOTION_DURATION, progress};
use crate::theme::{self, ICON_SM, Palette, RADIUS_TOAST, RADIUS_TOAST_ACTION, TOAST_MAX_WIDTH};
use crate::ui::controls::{IgnoreInput, Motion};
use crate::ui::icons::{Icon, icon};

/// Sonner's default visible toast count.
pub const TOAST_MAX_VISIBLE: usize = 3;
/// Sonner's default toast duration used by the web app.
pub const TOAST_DURATION_MS: u64 = 5000;

/// Owned toast item rendered by [`toast_layer`]. Order in a slice is oldest to newest.
#[derive(Debug, Clone)]
pub struct ToastEntry<Message> {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub action_label: Option<String>,
    pub on_action: Option<Message>,
    pub on_close: Message,
    pub entered_at: Instant,
    pub dismissed_at: Option<Instant>,
}

impl<Message> ToastEntry<Message> {
    pub fn new(id: u64, title: impl Into<String>, on_close: Message) -> Self {
        Self {
            id,
            title: title.into(),
            description: None,
            action_label: None,
            on_action: None,
            on_close,
            entered_at: Instant::now(),
            dismissed_at: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(message);
        self
    }
}

fn visible_range(len: usize) -> std::ops::Range<usize> {
    len.saturating_sub(TOAST_MAX_VISIBLE)..len
}

fn toast_style(p: Palette) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| {
        let shadow = crate::theme::shadow::toast(p.dark);
        container::Style {
            text_color: Some(p.ink.c950),
            background: Some(Background::Color(p.background)),
            border: Border {
                color: p.ink.c250,
                width: 1.0,
                radius: RADIUS_TOAST.into(),
            },
            shadow,
            ..Default::default()
        }
    }
}

fn action_button<'a, Message: Clone + 'a>(
    label: &'a str,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_button(
        container(
            text(label)
                .size(11.5)
                .font(theme::font(Weight::Medium))
                .color(palette.ink.c950),
        )
        .center_y(Length::Fill),
    )
    .height(Length::Fixed(28.0))
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 10.0,
        right: 10.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        );
        iced::widget::button::Style {
            background: Some(Background::Color(if hovered {
                palette.ink.c100
            } else {
                palette.background
            })),
            text_color: palette.ink.c950,
            border: Border::default()
                .color(palette.ink.c250)
                .width(1.0)
                .rounded(8.0),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .on_press(message)
    .into()
}

fn close_button<'a, Message: Clone + 'a>(message: Message, p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let glyph = icon(Icon::X, ICON_SM, palette.ink.c700);
    iced_button(container(glyph).center(Length::Fill))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(Padding::from(0))
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: hovered.then_some(Background::Color(palette.ink.c100)),
                text_color: palette.ink.c700,
                border: Border::default().rounded(RADIUS_TOAST_ACTION),
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(message)
        .into()
}

fn toast_card<'a, Message: Clone + 'a>(
    entry: &'a ToastEntry<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let title = text(&entry.title)
        .size(12.5)
        .font(theme::font(Weight::Medium))
        .color(p.ink.c950);
    let mut body_items: Vec<Element<'a, Message>> = vec![title.into()];
    if let Some(description) = &entry.description {
        body_items.push(
            text(description)
                .size(11.5)
                .font(theme::font(Weight::Normal))
                .color(p.ink.c700)
                .into(),
        );
    }
    let body = Column::with_children(body_items)
        .spacing(2.0)
        .width(Length::Fill);

    let mut row_items: Vec<Element<'a, Message>> = vec![body.into()];
    if let (Some(label), Some(message)) = (&entry.action_label, &entry.on_action) {
        row_items.push(action_button(label, message.clone(), p));
    }
    row_items.push(close_button(entry.on_close.clone(), p));
    let row = Row::with_children(row_items)
        .spacing(10.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);

    opaque(
        container(row)
            .padding(Padding {
                top: 16.0,
                bottom: 16.0,
                left: 18.0,
                right: 18.0,
            })
            .width(Length::Fill)
            .style(toast_style(*p)),
    )
}

fn toast_motion_progress<Message>(entry: &ToastEntry<Message>, now: Instant) -> f32 {
    if let Some(dismissed_at) = entry.dismissed_at {
        let t = progress(
            now.saturating_duration_since(dismissed_at),
            TOAST_EXIT_DURATION,
        );
        1.0 - Curve::Overlay.evaluate(t)
    } else {
        let t = progress(
            now.saturating_duration_since(entry.entered_at),
            TOAST_MOTION_DURATION,
        );
        Curve::Overlay.evaluate(t)
    }
}

pub fn toast_layer<'a, Message: Clone + 'a>(
    toasts: &'a [ToastEntry<Message>],
    p: &Palette,
) -> Element<'a, Message> {
    if toasts.is_empty() {
        return container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }
    let now = Instant::now();
    let cards: Vec<Element<'a, Message>> = toasts[visible_range(toasts.len())]
        .iter()
        .map(|entry| {
            let motion = toast_motion_progress(entry, now);
            let card: Element<'a, Message> =
                Motion::slide_from_bottom(toast_card(entry, p), 1.0 - motion).into();
            let card: Element<'a, Message> = if entry.dismissed_at.is_some() {
                IgnoreInput::new(card).into()
            } else {
                card
            };
            container(card)
                .width(Length::Fill)
                .max_width(TOAST_MAX_WIDTH)
                .into()
        })
        .collect();
    let stack = Column::with_children(cards)
        .spacing(8.0)
        .width(Length::Fill)
        .align_x(Horizontal::Right);
    container(stack)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Bottom)
        .padding(Padding::from([16, 16]))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_range_keeps_the_newest_three_toasts() {
        assert_eq!(visible_range(0), 0..0);
        assert_eq!(visible_range(2), 0..2);
        assert_eq!(visible_range(3), 0..3);
        assert_eq!(visible_range(5), 2..5);
    }

    #[test]
    fn toast_entry_builder_attaches_action() {
        let entry = ToastEntry::new(7, "done", ())
            .description("desc")
            .action("undo", ());
        assert_eq!(entry.id, 7);
        assert_eq!(entry.title, "done");
        assert_eq!(entry.description.as_deref(), Some("desc"));
        assert_eq!(entry.action_label.as_deref(), Some("undo"));
        assert!(entry.on_action.is_some());
    }
}
