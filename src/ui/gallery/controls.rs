//! Base control sections of the Gallery page.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::tooltip::Position;
use iced::widget::{Id, Row, column, container, row, text};
use iced::{Background, Border, Element, Length, Padding};

use super::Message;
use super::state::{Gallery, SEARCH_INPUT_ID};
use crate::strings::{GalleryMessages, Messages};
use crate::theme::{self, FONT_XS, ICON_MD, Palette, RADIUS_CARD};
use crate::ui::controls::{
    AvatarSize, BadgeVariant, ButtonSize, ButtonVariant, avatar, badge, button, button_content,
    checkbox, kbd, progress, text_editor, text_input, text_input_with_id, tooltip,
};
use crate::ui::icons::{Icon, icon};

pub(super) fn section<'a>(
    title: &'a str,
    body: Element<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let heading = text(title)
        .font(theme::font(Weight::Semibold))
        .size(13.0)
        .color(p.foreground);
    container(column![heading, body].spacing(14))
        .padding(Padding::from([20, 20]))
        .width(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(palette.card_foreground),
            background: Some(Background::Color(palette.card)),
            border: Border::default()
                .color(palette.border)
                .width(1.0)
                .rounded(RADIUS_CARD),
            ..Default::default()
        })
        .into()
}

fn caption<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    text(label)
        .size(FONT_XS)
        .font(theme::font(Weight::Medium))
        .color(p.muted_foreground)
        .into()
}

pub(super) fn buttons_section<'a>(g: &'a GalleryMessages, p: &Palette) -> Element<'a, Message> {
    const VARIANTS: [ButtonVariant; 6] = [
        ButtonVariant::Default,
        ButtonVariant::Outline,
        ButtonVariant::Secondary,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ];
    let variants: Vec<Element<'a, Message>> = VARIANTS
        .iter()
        .zip(g.variant_labels.iter())
        .map(|(variant, label)| {
            button(
                *label,
                *variant,
                ButtonSize::Default,
                Some(Message::Nothing),
                p,
            )
        })
        .collect();

    const SIZES: [ButtonSize; 4] = [
        ButtonSize::Xs,
        ButtonSize::Sm,
        ButtonSize::Default,
        ButtonSize::Lg,
    ];
    let sizes: Vec<Element<'a, Message>> = SIZES
        .iter()
        .zip(g.size_labels.iter())
        .map(|(size, label)| {
            button(
                *label,
                ButtonVariant::Default,
                *size,
                Some(Message::Nothing),
                p,
            )
        })
        .collect();

    let icons = row![
        button_content(
            icon(Icon::Plus, ICON_MD, p.foreground),
            ButtonVariant::Outline,
            ButtonSize::IconSm,
            Some(Message::Nothing),
            p
        ),
        button_content(
            icon(Icon::Pencil, ICON_MD, p.secondary_foreground),
            ButtonVariant::Secondary,
            ButtonSize::IconSm,
            Some(Message::Nothing),
            p
        ),
        button_content(
            icon(Icon::Trash2, ICON_MD, p.destructive),
            ButtonVariant::Destructive,
            ButtonSize::IconSm,
            Some(Message::Nothing),
            p
        ),
        button(
            g.disabled_label,
            ButtonVariant::Default,
            ButtonSize::Default,
            None,
            p
        ),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let second_row = row![Row::with_children(sizes).spacing(8), icons,]
        .spacing(16)
        .align_y(Vertical::Center);
    let body = column![Row::with_children(variants).spacing(8), second_row,]
        .spacing(12)
        .into();
    section(g.section_buttons, body, p)
}

pub(super) fn inputs_section<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let search = text_input_with_id(
        m.workspace.search_placeholder,
        &app.search_input,
        Message::SearchChanged,
        Id::new(SEARCH_INPUT_ID),
        p,
    );
    let title = text_input(
        m.dialogs.title_placeholder,
        &app.title_input,
        Message::TitleChanged,
        p,
    );
    let inputs = row![
        container(search).width(Length::FillPortion(1)),
        container(title).width(Length::FillPortion(1)),
    ]
    .spacing(12);
    let editor = text_editor(
        &app.editor,
        m.dialogs.description_placeholder,
        Message::EditorAction,
        p,
    );
    let body = column![inputs, editor].spacing(12).into();
    section(g.section_inputs, body, p)
}

pub(super) fn selection_section<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    p: &Palette,
) -> Element<'a, Message> {
    let checkbox_el = checkbox(app.checked, g.checkbox_label, Message::CheckboxToggled, p);
    section(g.section_selection, checkbox_el, p)
}

pub(super) fn display_section<'a>(
    _app: &'a Gallery,
    g: &'a GalleryMessages,
    p: &Palette,
) -> Element<'a, Message> {
    let avatars = row![
        avatar(g.avatar_initials, AvatarSize::Sm, p),
        avatar(g.avatar_initials, AvatarSize::Md, p),
        avatar(g.avatar_initials, AvatarSize::Lg, p),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    const BADGES: [BadgeVariant; 4] = [
        BadgeVariant::Default,
        BadgeVariant::Secondary,
        BadgeVariant::Outline,
        BadgeVariant::Destructive,
    ];
    let badges: Vec<Element<'a, Message>> = BADGES
        .iter()
        .zip(g.badge_labels.iter())
        .map(|(variant, label)| badge(label, *variant, p))
        .collect();

    let progress_column = column![caption(g.progress_label, p), progress(60.0, p)]
        .spacing(6)
        .width(Length::Fixed(200.0));
    let display_row = row![
        avatars,
        Row::with_children(badges).spacing(6),
        kbd(g.kbd_label, p),
        progress_column,
    ]
    .spacing(20)
    .align_y(Vertical::Center);

    let tooltip_trigger = button(
        g.tooltip_trigger,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(Message::Nothing),
        p,
    );
    let tooltip_el = tooltip(tooltip_trigger, g.tooltip_hint, Position::Bottom, p);
    let body = column![display_row, tooltip_el].spacing(14).into();
    section(g.section_display, body, p)
}
