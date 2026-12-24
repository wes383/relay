//! Anchored popover panel matching the shadcn Popover primitive.

use iced::widget::scrollable::Direction;
use iced::widget::{column, container, scrollable};
use iced::{Element, Length, Padding};

use super::anchored::{AnchorAlign, Anchored};
use super::style::popover_panel_style;
use crate::logic::animation::{POPOVER_CLOSE_DURATION, POPOVER_DURATION};
use crate::theme::Palette;
use crate::ui::controls::{menu_scrollbar, scrollable_style};

/// Popover content width (`w-72` in the web component).
pub const POPOVER_WIDTH: f32 = 288.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopoverOptions {
    pub width: f32,
    pub padding: Padding,
    pub max_height: Option<f32>,
    pub scrollable: bool,
}

impl Default for PopoverOptions {
    fn default() -> Self {
        Self {
            width: POPOVER_WIDTH,
            padding: Padding::from([16, 16]),
            max_height: None,
            scrollable: false,
        }
    }
}

pub fn popover<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    content: Element<'a, Message>,
    open: bool,
    on_dismiss: Message,
    align: AnchorAlign,
    p: &Palette,
) -> Element<'a, Message> {
    popover_with_options(
        trigger,
        content,
        open,
        on_dismiss,
        align,
        PopoverOptions::default(),
        p,
    )
}

pub fn popover_with_options<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    content: Element<'a, Message>,
    open: bool,
    on_dismiss: Message,
    align: AnchorAlign,
    options: PopoverOptions,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let body: Element<'a, Message> = if options.scrollable {
        let inner = container(content)
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                left: options.padding.left,
                right: options.padding.right,
            })
            .width(Length::Fill);
        scrollable(column![inner].width(Length::Fill))
            .direction(Direction::Vertical(menu_scrollbar()))
            .width(Length::Fill)
            .height(Length::Shrink)
            .style(scrollable_style(palette))
            .into()
    } else {
        content
    };
    let panel_padding = if options.scrollable {
        // Keep the scrollbar at the panel edge so every floating menu has
        // the same 3 px visual right gap; horizontal inset lives inside
        // the scrollable content instead.
        Padding {
            top: options.padding.top,
            bottom: options.padding.bottom,
            left: 0.0,
            right: 0.0,
        }
    } else {
        options.padding
    };
    let mut panel = container(body)
        .padding(panel_padding)
        .width(Length::Fixed(options.width))
        .style(popover_panel_style(palette));
    if let Some(max_height) = options.max_height {
        panel = panel.max_height(max_height);
    }
    Anchored::new(trigger, panel, open, Some(on_dismiss))
        .align(align)
        .gap(4.0)
        .duration(POPOVER_DURATION)
        .close_duration(POPOVER_CLOSE_DURATION)
        .into()
}
