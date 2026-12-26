use super::*;
use crate::logic::animation::ChevronRotation;
use crate::theme::{
    self, CONTROL_LG, CONTROL_MD, FONT_SM, FONT_XS, ICON_MD, Palette, RADIUS_LG, SPACE_1_5,
};
use crate::ui::controls::{menu_scrollbar, rotating_chevron, scrollable_style};
use crate::ui::icons::{Icon, icon};
use iced::alignment::Vertical;
use iced::border::Border;
use iced::font::Weight;
use iced::widget::scrollable::Direction;
use iced::widget::{Row, button as iced_button, column, container, scrollable, text};
use iced::{Background, Color, Element, Length, Padding, Shadow, Theme};

pub(in crate::ui::overlay::select) const SETTINGS_RADIUS: f32 = 9.0;

pub(in crate::ui::overlay::select) const SETTINGS_MENU_RADIUS: f32 = 10.0;

pub(in crate::ui::overlay::select) const SETTINGS_MENU_MAX_HEIGHT: f32 = 280.0;

pub(in crate::ui::overlay::select) const SETTINGS_ITEM_HEIGHT: f32 = 30.0;

pub(in crate::ui::overlay::select) const SETTINGS_ITEM_RADIUS: f32 = 7.0;

#[allow(clippy::too_many_arguments)]
pub(in crate::ui::overlay::select) fn trigger<'a, Message: Clone + 'a>(
    label: &'a str,
    selected_icon: Option<Icon>,
    has_value: bool,
    width: Length,
    variant: SelectVariant,
    open: bool,
    on_open: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let settings = variant == SelectVariant::Settings;
    let text_color = if settings {
        palette.ink.c950
    } else if has_value {
        palette.foreground
    } else {
        palette.muted_foreground
    };
    let font_size = if settings { FONT_XS } else { FONT_SM };
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if let Some(icon_kind) = selected_icon {
        parts.push(icon(icon_kind, 14.0, palette.ink.c700));
    }
    parts.push(
        container(
            text(label)
                .size(font_size)
                .font(theme::font(Weight::Normal))
                .color(text_color)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true)
        .into(),
    );
    let chevron_color = if settings {
        palette.ink.c500
    } else {
        palette.muted_foreground
    };
    parts.push(rotating_chevron(
        ICON_MD,
        chevron_color,
        2.0,
        open,
        ChevronRotation::Dropdown,
    ));
    let content = Row::with_children(parts)
        .spacing(SPACE_1_5)
        .align_y(Vertical::Center)
        .width(Length::Fill);
    iced_button(container(content).center_y(Length::Fill))
        .width(width)
        .height(Length::Fixed(if settings {
            CONTROL_LG
        } else {
            CONTROL_MD
        }))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: if settings { 12.0 } else { 10.0 },
            right: 8.0,
        })
        .style(move |_, status| {
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
            );
            let (background, border_color, radius) = if settings {
                (
                    if hovered {
                        palette.ink.c50
                    } else {
                        palette.background
                    },
                    palette.ink.c200,
                    SETTINGS_RADIUS,
                )
            } else {
                (
                    if hovered {
                        theme::alpha(palette.input, 0.5)
                    } else if palette.dark {
                        theme::alpha(palette.input, 0.3)
                    } else {
                        Color::TRANSPARENT
                    },
                    palette.input,
                    RADIUS_LG,
                )
            };
            iced::widget::button::Style {
                background: Some(Background::Color(background)),
                text_color,
                border: Border::default()
                    .color(border_color)
                    .width(1.0)
                    .rounded(radius),
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(on_open)
        .into()
}

pub(in crate::ui::overlay::select) fn settings_item_button<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    highlighted: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    iced_button(
        container(content)
            .width(Length::Fill)
            .center_y(Length::Fill),
    )
    .height(Length::Fixed(SETTINGS_ITEM_HEIGHT))
    .width(Length::Fill)
    .padding(Padding {
        top: 0.0,
        bottom: 0.0,
        left: 8.0,
        right: 8.0,
    })
    .style(move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        ) || highlighted;
        iced::widget::button::Style {
            background: hovered.then_some(Background::Color(palette.ink.c150)),
            text_color: if hovered {
                palette.ink.c950
            } else {
                palette.ink.c900
            },
            border: Border::default().rounded(SETTINGS_ITEM_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .on_press(on_press)
    .into()
}

pub(in crate::ui::overlay::select) fn settings_menu_panel<'a, Message: 'a>(
    children: Vec<Element<'a, Message>>,
    width: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let rows: Vec<Element<'a, Message>> = children
        .into_iter()
        .map(|child| {
            container(child)
                .padding(Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: 4.0,
                    right: 4.0,
                })
                .width(Length::Fill)
                .into()
        })
        .collect();
    let list = scrollable(column(rows).width(Length::Fill))
        .direction(Direction::Vertical(menu_scrollbar()))
        .width(Length::Fill)
        .height(Length::Shrink)
        .style(scrollable_style(*p));
    let palette = *p;
    container(list)
        .padding(Padding {
            top: 4.0,
            bottom: 4.0,
            left: 0.0,
            right: 0.0,
        })
        .width(Length::Fixed(width))
        .max_height(SETTINGS_MENU_MAX_HEIGHT)
        .style(move |_: &Theme| container::Style {
            text_color: Some(palette.ink.c900),
            background: Some(Background::Color(palette.background)),
            border: Border::default()
                .color(palette.ink.c200)
                .width(1.0)
                .rounded(SETTINGS_MENU_RADIUS),
            shadow: crate::theme::shadow::fade(
                crate::theme::shadow::select_menu(palette.dark),
                palette.fade,
            ),
            ..Default::default()
        })
        .into()
}
