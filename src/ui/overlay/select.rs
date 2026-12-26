//! Custom Select: a styled trigger plus an anchored checkable option list.

use iced::alignment::Vertical;

use iced::font::Weight;

use iced::widget::{Row, space, text};

use iced::{Element, Length};

use super::anchored::{AnchorAlign, Anchored};

use super::dropdown::{MenuItemVariant, item_button, menu_panel_with_width};

use crate::theme::{self, FONT_SM, FONT_XS, ICON_MD, Palette, SPACE_2};

use crate::ui::icons::{Icon, icon};

mod parts;

pub(in crate::ui::overlay::select) use self::parts::trigger;

pub(in crate::ui::overlay::select) use self::parts::settings_item_button;

pub(in crate::ui::overlay::select) use self::parts::settings_menu_panel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectVariant {
    Default,
    Settings,
}

#[derive(Clone)]
pub struct SelectOption<'a, T> {
    pub value: T,
    pub label: &'a str,
    pub icon: Option<Icon>,
}

impl<'a, T> SelectOption<'a, T> {
    pub fn new(value: T, label: &'a str) -> Self {
        Self {
            value,
            label,
            icon: None,
        }
    }

    pub fn with_icon(value: T, label: &'a str, icon: Icon) -> Self {
        Self {
            value,
            label,
            icon: Some(icon),
        }
    }
}

/// Trigger and dismissal messages for [`select`].
pub struct SelectEvents<Message> {
    pub on_open: Message,
    pub on_dismiss: Message,
}

pub struct SelectConfig<Message> {
    pub open: bool,
    pub events: SelectEvents<Message>,
    pub trigger_width: Length,
    pub menu_width: f32,
    pub align: AnchorAlign,
    pub variant: SelectVariant,
    pub highlighted: Option<usize>,
}

impl<Message> SelectConfig<Message> {
    pub fn new(
        open: bool,
        events: SelectEvents<Message>,
        trigger_width: Length,
        menu_width: f32,
    ) -> Self {
        Self {
            open,
            events,
            trigger_width,
            menu_width,
            align: AnchorAlign::Start,
            variant: SelectVariant::Default,
            highlighted: None,
        }
    }

    pub fn align(mut self, align: AnchorAlign) -> Self {
        self.align = align;
        self
    }

    pub fn variant(mut self, variant: SelectVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn highlighted(mut self, highlighted: Option<usize>) -> Self {
        self.highlighted = highlighted;
        self
    }
}

pub fn select<'a, Message: Clone + 'a, T: Clone + PartialEq + 'a>(
    placeholder: &'a str,
    options: Vec<SelectOption<'a, T>>,
    selected: Option<&T>,
    config: SelectConfig<Message>,
    on_select: impl Fn(T) -> Message + 'a,
    p: &Palette,
) -> Element<'a, Message> {
    let SelectConfig {
        open,
        events,
        trigger_width,
        menu_width,
        align,
        variant,
        highlighted,
    } = config;
    let SelectEvents {
        on_open,
        on_dismiss,
    } = events;
    let selected_option =
        selected.and_then(|value| options.iter().find(|option| &option.value == value));
    let selected_label = selected_option.map(|option| option.label);
    let selected_icon = selected_option.and_then(|option| option.icon);
    let trigger_label = selected_label.unwrap_or(placeholder);
    let trigger = trigger(
        trigger_label,
        selected_icon,
        selected_label.is_some(),
        trigger_width,
        variant,
        open,
        on_open,
        p,
    );
    let settings = variant == SelectVariant::Settings;
    let base_palette = *p;
    let selected_value = selected.cloned();
    let popup_builder = move |popup_p: &Palette| {
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(options.len());
        for (index, option) in options.iter().enumerate() {
            let is_selected = selected_value
                .as_ref()
                .is_some_and(|value| value == &option.value);
            let is_highlighted = highlighted == Some(index);
            let mut parts: Vec<Element<'a, Message>> = Vec::new();
            if let Some(icon_kind) = option.icon {
                parts.push(icon(icon_kind, 14.0, popup_p.ink.c700));
            }
            parts.push(
                text(option.label)
                    .size(if settings { FONT_XS } else { FONT_SM })
                    .line_height(if settings { 1.5 } else { 1.0 })
                    .font(theme::font(Weight::Normal))
                    .color(if settings {
                        popup_p.ink.c900
                    } else {
                        popup_p.popover_foreground
                    })
                    .into(),
            );
            parts.push(space().width(Length::Fill).into());
            if is_selected {
                parts.push(icon(
                    Icon::Check,
                    ICON_MD,
                    if settings {
                        popup_p.ink.c950
                    } else {
                        popup_p.popover_foreground
                    },
                ));
            } else {
                parts.push(space().width(Length::Fixed(ICON_MD)).into());
            }
            let content = Row::with_children(parts)
                .spacing(SPACE_2)
                .align_y(Vertical::Center)
                .width(Length::Fill);
            rows.push(if settings {
                settings_item_button(
                    content.into(),
                    is_highlighted,
                    on_select(option.value.clone()),
                    popup_p,
                )
            } else {
                item_button(
                    content.into(),
                    MenuItemVariant::Default,
                    false,
                    is_highlighted,
                    on_select(option.value.clone()),
                    popup_p,
                )
            });
        }
        if settings {
            settings_menu_panel(rows, menu_width, popup_p)
        } else {
            menu_panel_with_width(rows, menu_width, popup_p)
        }
    };

    Anchored::new(trigger, base_palette, popup_builder, open, Some(on_dismiss))
        .align(align)
        .gap(4.0)
        .into()
}
