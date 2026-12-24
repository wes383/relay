//! Non-blocking autosave failure banner and the close-flush failure prompt.

use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Background, Border, Element, Length};

use crate::app::{Message, RelayApp};
use crate::strings::messages;
use crate::theme::{self, Palette};
use crate::ui::controls::{ButtonSize, ButtonVariant, button};
use crate::ui::overlay::center_layer;

const CLOSE_CARD_WIDTH: f32 = 432.0;

pub fn save_banner<'a>(app: &'a RelayApp, p: &Palette) -> Option<Element<'a, Message>> {
    if !app.is_bootstrapped() || app.recovery().is_some() {
        return None;
    }
    let m = messages(app.settings.locale);
    let border = p.border;
    let background = p.muted;
    let make_bar = |label: &'static str, action: Option<Element<'a, Message>>| {
        let mut content = row![
            text(label)
                .size(theme::FONT_XS)
                .color(p.foreground)
                .width(Length::Fill),
        ]
        .spacing(theme::SPACE_2)
        .align_y(iced::alignment::Vertical::Center);
        if let Some(action) = action {
            content = content.push(action);
        }
        container(content)
            .width(Length::Fill)
            .padding(iced::Padding {
                top: theme::SPACE_2,
                bottom: theme::SPACE_2,
                left: theme::SPACE_3,
                right: theme::SPACE_3,
            })
            .style(move |_| container::Style {
                background: Some(Background::Color(background)),
                border: Border::default().color(border).width(1.0),
                ..Default::default()
            })
            .into()
    };

    if app.storage_unavailable() {
        return Some(make_bar(m.storage.no_path_banner, None));
    }
    if app.save_error().is_some() {
        let retry: Element<'a, Message> = button(
            m.storage.retry,
            ButtonVariant::Outline,
            ButtonSize::Xs,
            Some(Message::RetrySaveNow),
            p,
        );
        return Some(make_bar(m.storage.save_failed_banner, Some(retry)));
    }
    None
}

pub fn close_failed_layer<'a>(app: &'a RelayApp, p: &Palette) -> Option<Element<'a, Message>> {
    let error = app.close_flush_failed()?;
    let m = messages(app.settings.locale);
    let s = &m.storage;
    let footer = column![
        stack_button(
            s.close_retry,
            ButtonVariant::Default,
            Message::RetryCloseSave,
            p,
        ),
        stack_button(
            s.close_cancel,
            ButtonVariant::Outline,
            Message::CancelCloseSave,
            p,
        ),
        stack_button(
            s.close_discard,
            ButtonVariant::Destructive,
            Message::DiscardAndExit,
            p,
        ),
    ]
    .spacing(theme::SPACE_2);

    let card = container(
        column![
            text(s.close_failed_title)
                .size(theme::FONT_LG)
                .font(theme::font(Weight::Semibold))
                .color(p.card_foreground)
                .width(Length::Fill),
            text(s.close_failed_desc)
                .size(theme::FONT_SM)
                .color(p.muted_foreground)
                .width(Length::Fill),
            text(error.to_owned())
                .size(theme::FONT_XS)
                .color(p.muted_foreground)
                .width(Length::Fill),
            footer,
        ]
        .spacing(theme::SPACE_3),
    )
    .width(Length::Fixed(CLOSE_CARD_WIDTH))
    .padding(theme::SPACE_5)
    .style(card_style(*p));

    Some(center_layer(
        card.into(),
        Some(Message::CancelCloseSave),
        p,
        1.0,
        false,
    ))
}

fn card_style(p: Palette) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.card)),
        border: Border::default()
            .color(p.border)
            .width(1.0)
            .rounded(theme::RADIUS_XL),
        ..Default::default()
    }
}

fn stack_button<'a>(
    label: &'static str,
    variant: ButtonVariant,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    container(button(
        label,
        variant,
        ButtonSize::Default,
        Some(message),
        p,
    ))
    .width(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .into()
}
