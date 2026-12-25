use super::*;
use crate::theme::{
    self, FONT_SM, FONT_XS, ICON_MD, Palette, RADIUS_MENU_ITEM, SPACE_1_5, SPACE_2_5,
};
use crate::ui::icons::{Icon, icon};
use iced::alignment::Vertical;
use iced::border::Border;
use iced::font::Weight;
use iced::widget::{Row, button as iced_button, container, space, text};
use iced::{Background, Element, Length, Padding};

pub(crate) fn item_button<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    variant: MenuItemVariant,
    disabled: bool,
    highlighted: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let centered = container(content)
        .width(Length::Fill)
        .center_y(Length::Fill);
    let mut widget = iced_button(centered)
        .height(Length::Fixed(MENU_ITEM_HEIGHT))
        .width(Length::Fill)
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: SPACE_2_5,
            right: SPACE_2_5,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            ) || highlighted;
            let background = if hovered && !disabled {
                Some(Background::Color(match variant {
                    MenuItemVariant::Default => palette.accent,
                    MenuItemVariant::Destructive => theme::scale_alpha(
                        palette.destructive,
                        if palette.dark { 0.2 } else { 0.1 },
                    ),
                }))
            } else {
                None
            };
            iced::widget::button::Style {
                background,
                text_color: if disabled {
                    theme::scale_alpha(palette.popover_foreground, 0.5)
                } else {
                    palette.popover_foreground
                },
                border: Border::default().rounded(RADIUS_MENU_ITEM),
                shadow: iced::Shadow::default(),
                snap: true,
            }
        });
    if !disabled {
        widget = widget.on_press(on_press);
    }
    widget.into()
}

pub(in crate::ui::overlay::dropdown) fn item_row<'a, Message: Clone + 'a>(
    item: MenuItem<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let (base_color, disabled) = match item.variant {
        MenuItemVariant::Default => (palette.popover_foreground, item.disabled),
        MenuItemVariant::Destructive => (palette.destructive, item.disabled),
    };
    let color = if disabled {
        theme::scale_alpha(base_color, 0.5)
    } else {
        base_color
    };
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if let Some(icon) = item.icon {
        parts.push(icon_widget(icon, color));
    }
    parts.push(
        text(item.label)
            .size(FONT_SM)
            .font(theme::font(Weight::Normal))
            .color(color)
            .into(),
    );
    if let Some(shortcut) = item.shortcut {
        parts.push(space().width(Length::Fill).into());
        parts.push(
            text(shortcut)
                .size(FONT_XS)
                .font(theme::font(Weight::Normal))
                .color(theme::scale_alpha(
                    palette.muted_foreground,
                    if disabled { 0.5 } else { 1.0 },
                ))
                .into(),
        );
    } else if item.checked {
        parts.push(space().width(Length::Fill).into());
        parts.push(icon(Icon::Check, ICON_MD, color));
    }
    let content = Row::with_children(parts)
        .spacing(SPACE_1_5)
        .align_y(Vertical::Center)
        .width(Length::Fill);
    item_button(
        content.into(),
        item.variant,
        disabled,
        item.highlighted,
        item.on_press,
        p,
    )
}

pub(in crate::ui::overlay::dropdown) fn icon_widget<'a, Message: 'a>(
    icon_kind: Icon,
    color: iced::Color,
) -> Element<'a, Message> {
    icon(icon_kind, ICON_MD, color)
}
