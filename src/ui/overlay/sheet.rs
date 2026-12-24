//! Side sheet (drawer) panel for left, right, top, and bottom edges.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, opaque, stack};
use iced::{Element, Length, Padding};

use super::focus::DismissPolicy;
use super::header::title_block;
use super::layer::backdrop;
use super::style::sheet_panel_style;
use crate::theme::{ICON_MD, Palette, SHEET_DEFAULT_WIDTH, SPACE_4};
use crate::ui::controls::{ButtonSize, ButtonVariant, button_content};
use crate::ui::icons::{Icon, icon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    Right,
    Bottom,
    Left,
}

/// Props for [`sheet_layer`].
pub struct SheetProps<'a, Message> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub body: Option<Element<'a, Message>>,
    pub footer: Option<Element<'a, Message>>,
    pub side: SheetSide,
    pub on_close: Message,
    pub policy: DismissPolicy,
    pub width: f32,
    pub show_close: bool,
}

impl<'a, Message: Clone + 'a> SheetProps<'a, Message> {
    pub fn new(title: &'a str, side: SheetSide, on_close: Message) -> Self {
        Self {
            title,
            description: None,
            body: None,
            footer: None,
            side,
            on_close,
            policy: DismissPolicy::ALLOW,
            width: SHEET_DEFAULT_WIDTH,
            show_close: true,
        }
    }
}

pub fn sheet_layer<'a, Message: Clone + 'a>(
    props: SheetProps<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let SheetProps {
        title,
        description,
        body,
        footer,
        side,
        on_close,
        policy,
        width,
        show_close,
    } = props;
    let palette = *p;

    let header_right = if show_close { 44.0 } else { 16.0 };
    let header = container(title_block(title, description, p))
        .padding(Padding {
            top: 16.0,
            right: header_right,
            bottom: 16.0,
            left: 16.0,
        })
        .width(Length::Fill);

    let mut items: Vec<Element<'a, Message>> = vec![header.into()];
    if let Some(body) = body {
        items.push(
            container(body)
                .padding(Padding::from([0, 16]))
                .width(Length::Fill)
                .into(),
        );
    }
    if let Some(footer) = footer {
        items.push(
            container(footer)
                .padding(Padding::from([16, 16]))
                .width(Length::Fill)
                .into(),
        );
    }
    let content = column(items).spacing(SPACE_4).width(Length::Fill);

    let panel: Element<'a, Message> = match side {
        SheetSide::Left | SheetSide::Right => container(content)
            .width(Length::Fill)
            .max_width(width)
            .height(Length::Fill)
            .style(sheet_panel_style(palette))
            .into(),
        SheetSide::Top | SheetSide::Bottom => container(content)
            .width(Length::Fill)
            .style(sheet_panel_style(palette))
            .into(),
    };

    let panel_stack: Element<'a, Message> = if show_close {
        let glyph = icon(Icon::X, ICON_MD, palette.foreground);
        let close = button_content(
            glyph,
            ButtonVariant::Ghost,
            ButtonSize::IconSm,
            Some(on_close.clone()),
            p,
        );
        let close_layer = container(close)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Top)
            .padding(Padding::from([12, 12]));
        let layer = stack![panel, close_layer];
        match side {
            SheetSide::Left | SheetSide::Right => layer
                .width(Length::Fixed(width))
                .height(Length::Fill)
                .into(),
            SheetSide::Top | SheetSide::Bottom => {
                layer.width(Length::Fill).height(Length::Shrink).into()
            }
        }
    } else {
        panel
    };

    let (align_x, align_y) = match side {
        SheetSide::Left => (Horizontal::Left, Vertical::Top),
        SheetSide::Right => (Horizontal::Right, Vertical::Top),
        SheetSide::Top => (Horizontal::Left, Vertical::Top),
        SheetSide::Bottom => (Horizontal::Left, Vertical::Bottom),
    };
    let outer = container(opaque(panel_stack))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(align_x)
        .align_y(align_y);

    let backdrop_press = policy.allows_backdrop().then_some(on_close);
    stack![backdrop(backdrop_press, p), outer]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
