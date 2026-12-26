//! Shared context menu panel, item, label, separator, and submenu trigger styling.

use iced::alignment::Vertical;
use iced::border::Border;
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{button as iced_button, column, container, row, scrollable, space, text};
use iced::{Background, Color, Element, Length, Padding, Shadow, Theme};

use crate::app::{ContextSubmenuKind, Message};
use crate::logic::context_menu::{
    CONTEXT_MENU_ITEM_HEIGHT, SUBMENU_CLOSE_HOVER_DELAY, SUBMENU_OPEN_HOVER_DELAY,
};
use crate::theme::{self, Palette};
use crate::ui::controls::{hover_intent, menu_scrollbar, scrollable_style};
use crate::ui::icons::{Icon, icon};

pub(super) const RADIUS_MENU: f32 = 12.0;
pub(super) const RADIUS_ITEM: f32 = 7.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ItemVariant {
    Default,
    Destructive,
}

fn panel_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(p.ink.c900),
        background: Some(Background::Color(p.popover)),
        border: Border::default()
            .color(p.ink.c200)
            .width(1.0)
            .rounded(RADIUS_MENU),
        shadow: crate::theme::shadow::fade(crate::theme::shadow::context_menu(p.dark), p.fade),
        ..Default::default()
    }
}

fn vertical_padding() -> Padding {
    Padding {
        top: 4.0,
        bottom: 4.0,
        left: 0.0,
        right: 0.0,
    }
}

pub(super) fn menu_panel<'a>(
    children: Vec<Element<'a, Message>>,
    width: f32,
    p: &Palette,
) -> Element<'a, Message> {
    container(column(children).width(Length::Fill))
        .padding(vertical_padding())
        .width(Length::Fixed(width))
        .style(panel_style(*p))
        .into()
}

pub(super) fn scroll_menu_panel<'a>(
    children: Vec<Element<'a, Message>>,
    width: f32,
    max_height: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let list = scrollable(column(children).width(Length::Fill))
        .direction(Direction::Vertical(menu_scrollbar()))
        .width(Length::Fill)
        .height(Length::Shrink)
        .style(scrollable_style(*p));
    container(list)
        .padding(vertical_padding())
        .width(Length::Fixed(width))
        .max_height(max_height)
        .style(panel_style(*p))
        .into()
}

pub(super) fn item_frame<'a>(button: Element<'a, Message>) -> Element<'a, Message> {
    container(button)
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 4.0,
            right: 4.0,
        })
        .width(Length::Fill)
        .into()
}

pub(super) fn item_button<'a>(
    content: Element<'a, Message>,
    variant: ItemVariant,
    disabled: bool,
    active: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let centered = container(content)
        .width(Length::Fill)
        .center_y(Length::Fill);
    let mut widget = iced_button(centered)
        .height(Length::Fixed(CONTEXT_MENU_ITEM_HEIGHT))
        .width(Length::Fill)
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
            let background = if (hovered || active) && !disabled {
                Some(Background::Color(match variant {
                    ItemVariant::Default => palette.ink.c150,
                    ItemVariant::Destructive => palette.p1_soft,
                }))
            } else {
                None
            };
            let base = match variant {
                ItemVariant::Default => palette.ink.c900,
                ItemVariant::Destructive => palette.destructive,
            };
            iced::widget::button::Style {
                background,
                text_color: if disabled {
                    theme::scale_alpha(base, 0.45)
                } else {
                    base
                },
                border: Border::default().rounded(RADIUS_ITEM),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    if !disabled {
        widget = widget.on_press(on_press);
    }
    widget.into()
}

pub(super) fn item_colors(variant: ItemVariant, disabled: bool, p: &Palette) -> (Color, Color) {
    let base = match variant {
        ItemVariant::Default => p.ink.c900,
        ItemVariant::Destructive => p.destructive,
    };
    let icon_color = match variant {
        ItemVariant::Default => p.ink.c700,
        ItemVariant::Destructive => p.destructive,
    };
    if disabled {
        (
            theme::scale_alpha(base, 0.45),
            theme::scale_alpha(icon_color, 0.45),
        )
    } else {
        (base, icon_color)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct ItemFlags {
    pub disabled: bool,
    pub close_submenu: bool,
    pub highlighted: bool,
}

pub(super) fn plain_item<'a>(
    label: &'a str,
    icon_kind: Option<Icon>,
    variant: ItemVariant,
    flags: ItemFlags,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let ItemFlags {
        disabled,
        close_submenu,
        highlighted,
    } = flags;
    let (text_color, icon_color) = item_colors(variant, disabled, p);
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if let Some(kind) = icon_kind {
        parts.push(icon(kind, 14.0, icon_color));
    }
    parts.push(
        text(label)
            .size(12.0)
            .line_height(1.5)
            .font(theme::font(Weight::Normal))
            .color(text_color)
            .into(),
    );
    let content = row(parts)
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);
    let button = item_frame(item_button(
        content.into(),
        variant,
        disabled,
        highlighted,
        on_press,
        p,
    ));
    if close_submenu {
        hover_intent(
            button,
            SUBMENU_CLOSE_HOVER_DELAY,
            Message::ContextMenuSubmenu(None),
        )
    } else {
        button
    }
}

pub(super) fn submenu_trigger<'a>(
    label: &'a str,
    icon_kind: Icon,
    submenu: ContextSubmenuKind,
    open: bool,
    highlighted: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let content = row![
        icon(icon_kind, 14.0, p.ink.c700),
        text(label)
            .size(12.0)
            .line_height(1.5)
            .font(theme::font(Weight::Normal))
            .color(if open || highlighted {
                p.ink.c950
            } else {
                p.ink.c900
            }),
        space().width(Length::Fill),
        icon(Icon::ChevronRight, 14.0, p.ink.c500),
    ]
    .spacing(8.0)
    .align_y(Vertical::Center)
    .width(Length::Fill);
    let button = item_frame(item_button(
        content.into(),
        ItemVariant::Default,
        false,
        open || highlighted,
        Message::ContextMenuSubmenu(Some(submenu)),
        p,
    ));
    hover_intent(
        button,
        SUBMENU_OPEN_HOVER_DELAY,
        Message::ContextMenuSubmenu(Some(submenu)),
    )
}

pub(super) fn menu_label<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    container(
        text(label)
            .size(10.5)
            .line_height(1.35)
            .font(theme::font(Weight::Medium))
            .color(p.ink.c700),
    )
    .padding(Padding {
        top: 6.0,
        bottom: 4.0,
        left: 14.0,
        right: 14.0,
    })
    .width(Length::Fill)
    .into()
}

pub(super) fn menu_separator<'a>(p: &Palette) -> Element<'a, Message> {
    let palette = *p;
    let line = container(space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.border)),
            ..Default::default()
        });
    container(line)
        .padding(Padding {
            top: 4.0,
            bottom: 4.0,
            ..Padding::ZERO
        })
        .width(Length::Fill)
        .into()
}
