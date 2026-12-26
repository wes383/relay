//! Action / cancel confirmation dialog without a corner close button.

use iced::widget::{column, container, row};
use iced::{Element, Length, Padding};

use super::focus::DismissPolicy;
use super::header::title_block;
use super::layer::center_layer;
use super::style::{card_style, divider_style};
use crate::theme::{DIALOG_MAX_WIDTH, Palette, SPACE_2, SPACE_4};
use crate::ui::controls::{ButtonSize, ButtonVariant, button};

/// Props for [`alert_dialog_layer`].
pub struct AlertDialogProps<'a, Message> {
    pub title: &'a str,
    pub description: Option<String>,
    pub body: Option<Element<'a, Message>>,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    pub on_confirm: Message,
    pub on_cancel: Message,
    pub confirm_variant: ButtonVariant,
    pub policy: DismissPolicy,
    pub width: f32,
    pub motion: f32,
    pub inert: bool,
}

impl<'a, Message: Clone + 'a> AlertDialogProps<'a, Message> {
    pub fn new(
        title: &'a str,
        confirm_label: &'a str,
        cancel_label: &'a str,
        on_confirm: Message,
        on_cancel: Message,
    ) -> Self {
        Self {
            title,
            description: None,
            body: None,
            confirm_label,
            cancel_label,
            on_confirm,
            on_cancel,
            confirm_variant: ButtonVariant::Default,
            policy: DismissPolicy::ALLOW,
            width: DIALOG_MAX_WIDTH,
            motion: 1.0,
            inert: false,
        }
    }
}

pub fn alert_dialog_layer<'a, Message: Clone + 'a>(
    props: AlertDialogProps<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let AlertDialogProps {
        title,
        description,
        body,
        confirm_label,
        cancel_label,
        on_confirm,
        on_cancel,
        confirm_variant,
        policy,
        width,
        motion,
        inert,
    } = props;
    let palette = *p;

    let mut sections: Vec<Element<'a, Message>> =
        vec![title_block(title, description.as_deref(), p)];
    if let Some(body) = body {
        sections.push(body);
    }
    let body_section = container(column(sections).spacing(SPACE_4))
        .padding(Padding::from([16, 16]))
        .width(Length::Fill);

    let rule = container(iced::widget::space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(divider_style(palette));
    let footer_row = row![
        button(
            cancel_label,
            ButtonVariant::Outline,
            ButtonSize::Default,
            Some(on_cancel.clone()),
            p
        ),
        button(
            confirm_label,
            confirm_variant,
            ButtonSize::Default,
            Some(on_confirm),
            p
        ),
    ]
    .spacing(SPACE_2);
    // Equal bottom and right insets keep the rightmost button the same
    // distance from the card's bottom and right edges.
    let footer_bar = container(footer_row)
        .padding(Padding {
            top: SPACE_2,
            right: SPACE_2,
            bottom: SPACE_2,
            left: SPACE_4,
        })
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right);

    let card = container(column![body_section, rule, footer_bar])
        .width(Length::Fixed(width))
        .style(card_style(palette));
    let backdrop_press = policy.allows_backdrop().then_some(on_cancel);
    center_layer(card.into(), backdrop_press, p, motion, inert)
}
