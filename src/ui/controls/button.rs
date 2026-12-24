//! shadcn-style button variants and sizes.

use iced::font::Weight;
use iced::widget::{button as iced_button, container, text};
use iced::{Element, Length, Padding};

use super::style::button_style;
use crate::theme::{self, Palette, RADIUS_LG};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    Default,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    pub(crate) const fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Xs => (24.0, 8.0, 12.0),
            Self::Sm => (28.0, 10.0, 12.8),
            Self::Default => (32.0, 10.0, 14.0),
            Self::Lg => (36.0, 10.0, 14.0),
            Self::Icon => (32.0, 0.0, 14.0),
            Self::IconXs => (24.0, 0.0, 12.0),
            Self::IconSm => (28.0, 0.0, 12.0),
            Self::IconLg => (36.0, 0.0, 14.0),
        }
    }
}

fn variant_text_color(p: Palette, variant: ButtonVariant, disabled: bool) -> iced::Color {
    let color = match variant {
        ButtonVariant::Default => p.primary_foreground,
        ButtonVariant::Outline | ButtonVariant::Ghost => p.foreground,
        ButtonVariant::Secondary => p.secondary_foreground,
        ButtonVariant::Destructive => p.destructive,
        ButtonVariant::Link => p.primary,
    };
    if disabled {
        theme::mix(color, p.background, 0.5)
    } else {
        color
    }
}

pub fn button<'a, Message: Clone + 'a>(
    label: impl Into<String>,
    variant: ButtonVariant,
    size: ButtonSize,
    on_press: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let (_, _, text_size) = size.metrics();
    let disabled = on_press.is_none();
    let label = text(label.into())
        .size(text_size)
        .font(theme::font(Weight::Medium))
        .color(variant_text_color(*p, variant, disabled));
    let content: Element<'a, Message> = container(label)
        .center_y(Length::Fill)
        .height(Length::Fill)
        .into();
    button_content(content, variant, size, on_press, p)
}

pub fn button_content<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    variant: ButtonVariant,
    size: ButtonSize,
    on_press: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let (height, pad_h, _) = size.metrics();
    let palette = *p;
    let square = matches!(
        size,
        ButtonSize::Icon | ButtonSize::IconXs | ButtonSize::IconSm | ButtonSize::IconLg
    );
    let body: Element<'a, Message> = if square {
        container(content.into()).center(Length::Fill).into()
    } else {
        container(content.into()).center_y(Length::Fill).into()
    };
    let mut widget = iced_button(body)
        .height(Length::Fixed(height))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: pad_h,
            right: pad_h,
        })
        .style(move |theme, status| {
            let mut style = button_style(palette, variant)(theme, status);
            style.border = iced::border::Border {
                color: style.border.color,
                width: style.border.width,
                radius: RADIUS_LG.into(),
            };
            style
        });
    if square {
        widget = widget.width(Length::Fixed(height));
    }
    if let Some(message) = on_press {
        widget = widget.on_press(message);
    }
    widget.into()
}
