//! Anchored popover panel matching the shadcn Popover primitive.

use iced::widget::scrollable::Direction;
use iced::widget::{column, container, scrollable};
use iced::{Element, Length, Padding};

use super::anchored::{AnchorAlign, Anchored};
use super::style::popover_panel_style;
use crate::logic::animation::{MENU_CLOSE_DURATION, MENU_DURATION};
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

pub fn popover<'a, Message: Clone + 'a, F>(
    trigger: impl Into<Element<'a, Message>>,
    build_content: F,
    open: bool,
    on_dismiss: Message,
    align: AnchorAlign,
    p: &Palette,
) -> Element<'a, Message>
where
    F: Fn(&Palette) -> Element<'a, Message> + 'a,
{
    popover_with_options(
        trigger,
        build_content,
        open,
        on_dismiss,
        align,
        PopoverOptions::default(),
        p,
    )
}

pub fn popover_with_options<'a, Message: Clone + 'a, F>(
    trigger: impl Into<Element<'a, Message>>,
    build_content: F,
    open: bool,
    on_dismiss: Message,
    align: AnchorAlign,
    options: PopoverOptions,
    p: &Palette,
) -> Element<'a, Message>
where
    F: Fn(&Palette) -> Element<'a, Message> + 'a,
{
    let base_palette = *p;
    let popup_builder = move |popup_p: &Palette| {
        let content = build_content(popup_p);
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
                .style(scrollable_style(*popup_p))
                .into()
        } else {
            content
        };
        let panel_padding = if options.scrollable {
            // Keep the scrollbar at the panel edge so every floating menu has
            // the same 3 px visual right gap.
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
            .style(popover_panel_style(*popup_p));
        if let Some(max_height) = options.max_height {
            panel = panel.max_height(max_height);
        }
        panel.into()
    };
    Anchored::new(trigger, base_palette, popup_builder, open, Some(on_dismiss))
        .align(align)
        .gap(4.0)
        .duration(MENU_DURATION)
        .close_duration(MENU_CLOSE_DURATION)
        .into()
}
