//! Modal dialog with a dimmed backdrop, close button, and optional footer.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::scrollable::Direction;
use iced::widget::{column, container, scrollable, space, stack};
use iced::{Element, Length, Padding};

use super::focus::DismissPolicy;
use super::header::title_block;
use super::layer::center_layer;
use super::style::{card_style, divider_style};
use crate::theme::{
    DIALOG_BODY_MAX_HEIGHT, DIALOG_MAX_WIDTH, ICON_MD, Palette, SPACE_1, SPACE_2, SPACE_4,
};
use crate::ui::controls::{ButtonSize, ButtonVariant, button_content, scrollable_style, scrollbar};
use crate::ui::icons::{Icon, icon};

/// Props for [`dialog_layer`]. Build with [`DialogProps::new`] and override fields as needed.
pub struct DialogProps<'a, Message> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub body: Option<Element<'a, Message>>,
    pub footer: Option<Element<'a, Message>>,
    pub on_close: Message,
    pub policy: DismissPolicy,
    pub width: f32,
    pub body_max_height: f32,
    pub viewport_height: Option<f32>,
    pub show_close: bool,
    pub motion: f32,
    pub inert: bool,
}

impl<'a, Message: Clone + 'a> DialogProps<'a, Message> {
    pub fn new(title: &'a str, on_close: Message) -> Self {
        Self {
            title,
            description: None,
            body: None,
            footer: None,
            on_close,
            policy: DismissPolicy::ALLOW,
            width: DIALOG_MAX_WIDTH,
            body_max_height: DIALOG_BODY_MAX_HEIGHT,
            viewport_height: None,
            show_close: true,
            motion: 1.0,
            inert: false,
        }
    }
}

const DIALOG_VIEWPORT_PADDING: f32 = SPACE_4 * 2.0;
const DIALOG_VIEWPORT_GAP: f32 = SPACE_2;
const DIALOG_HEADER_LINE_HEIGHT: f32 = 22.0;
const DIALOG_DESCRIPTION_HEIGHT: f32 = SPACE_2 + 20.0;
const DIALOG_FOOTER_HEIGHT: f32 = 1.0 + SPACE_2 * 2.0 + 32.0;

fn fit_body_max_height(
    preferred: f32,
    viewport_height: f32,
    has_description: bool,
    has_footer: bool,
) -> f32 {
    let header = SPACE_4 * 2.0
        + DIALOG_HEADER_LINE_HEIGHT
        + if has_description {
            DIALOG_DESCRIPTION_HEIGHT
        } else {
            0.0
        };
    let footer = if has_footer {
        DIALOG_FOOTER_HEIGHT
    } else {
        0.0
    };
    let available =
        viewport_height - DIALOG_VIEWPORT_PADDING - header - footer - DIALOG_VIEWPORT_GAP;
    preferred.min(available.max(0.0))
}

fn close_button<'a, Message: Clone + 'a>(on_close: Message, p: &Palette) -> Element<'a, Message> {
    let glyph = icon(Icon::X, ICON_MD, p.foreground);
    button_content(
        glyph,
        ButtonVariant::Ghost,
        ButtonSize::IconSm,
        Some(on_close),
        p,
    )
}

pub fn dialog_layer<'a, Message: Clone + 'a>(
    props: DialogProps<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let DialogProps {
        title,
        description,
        body,
        footer,
        on_close,
        policy,
        width,
        body_max_height,
        viewport_height,
        show_close,
        motion,
        inert,
    } = props;
    let has_description = description.is_some();
    let has_footer = footer.is_some();
    let body_max_height = match viewport_height {
        Some(height) => fit_body_max_height(body_max_height, height, has_description, has_footer),
        None => body_max_height,
    };
    let palette = *p;

    let header = container(title_block(title, description, p))
        .padding(Padding {
            top: SPACE_4,
            right: SPACE_4,
            bottom: SPACE_4,
            left: SPACE_4,
        })
        .width(Length::Fill);

    let mut items: Vec<Element<'a, Message>> = vec![header.into()];
    if let Some(body) = body {
        let body_content = container(body)
            .padding(Padding {
                top: 0.0,
                right: SPACE_4,
                bottom: SPACE_4,
                left: SPACE_4,
            })
            .width(Length::Fill);
        let scroll = scrollable(body_content)
            .direction(Direction::Vertical(scrollbar()))
            .width(Length::Fill)
            .style(scrollable_style(palette));
        items.push(
            container(scroll)
                .padding(Padding {
                    top: 0.0,
                    right: SPACE_1,
                    bottom: 0.0,
                    left: 0.0,
                })
                .width(Length::Fill)
                .max_height(body_max_height)
                .into(),
        );
    }

    if let Some(footer) = footer {
        let rule = container(space())
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(divider_style(palette));
        // Equal bottom and right insets keep the rightmost button the same
        // distance from the card's bottom and right edges.
        let footer_bar = container(footer)
            .padding(Padding {
                top: SPACE_2,
                right: SPACE_2,
                bottom: SPACE_2,
                left: SPACE_4,
            })
            .width(Length::Fill)
            .align_x(Horizontal::Right);
        items.push(rule.into());
        items.push(footer_bar.into());
    }

    let card = container(column(items))
        .width(Length::Fixed(width))
        .style(card_style(palette));

    let content: Element<'a, Message> = if show_close {
        let close_layer = container(close_button(on_close.clone(), p))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Top)
            .padding(Padding::from([8, 8]));
        stack![card, close_layer].width(Length::Fixed(width)).into()
    } else {
        card.into()
    };

    let backdrop_press = policy.allows_backdrop().then_some(on_close);
    center_layer(content, backdrop_press, p, motion, inert)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_height_shrinks_to_keep_dialog_inside_viewport() {
        assert_eq!(fit_body_max_height(520.0, 800.0, false, true), 520.0);
        let small = fit_body_max_height(520.0, 500.0, false, true);
        let smaller = fit_body_max_height(520.0, 420.0, false, true);
        assert!(small > 0.0 && small < 520.0);
        assert!(smaller > 0.0 && smaller < small);
        assert_eq!(fit_body_max_height(520.0, 120.0, false, true), 0.0);
        assert_eq!(fit_body_max_height(360.0, 800.0, false, true), 360.0);
    }
}
