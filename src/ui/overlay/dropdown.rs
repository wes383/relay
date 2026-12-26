//! Dropdown menu built on the anchored overlay widget.

use iced::font::Weight;

use iced::widget::scrollable::Direction;

use iced::widget::{column, container, scrollable, space, text};

use iced::{Element, Length, Padding};

use super::anchored::{AnchorAlign, Anchored};

use super::style::{divider_style, menu_panel_style};

use crate::theme::{self, FONT_XS, Palette, SPACE_1_5};

use crate::ui::controls::{menu_scrollbar, scrollable_style};

use crate::ui::icons::Icon;

mod items;

pub(crate) use self::items::item_button;

pub(in crate::ui::overlay::dropdown) use self::items::item_row;

pub const MENU_WIDTH: f32 = 208.0;

/// Maximum visible menu height; longer menus scroll inside the panel.
pub const MENU_MAX_HEIGHT: f32 = 280.0;

const MENU_ITEM_HEIGHT: f32 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItemVariant {
    Default,
    Destructive,
}

#[derive(Clone)]
pub struct MenuItem<'a, Message> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    pub shortcut: Option<&'a str>,
    pub on_press: Message,
    pub variant: MenuItemVariant,
    pub disabled: bool,
    pub checked: bool,
    pub highlighted: bool,
}

impl<'a, Message> MenuItem<'a, Message> {
    pub fn new(label: &'a str, on_press: Message) -> Self {
        Self {
            label,
            icon: None,
            shortcut: None,
            on_press,
            variant: MenuItemVariant::Default,
            disabled: false,
            checked: false,
            highlighted: false,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = MenuItemVariant::Destructive;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }
}

#[derive(Clone)]
pub enum MenuEntry<'a, Message> {
    Item(MenuItem<'a, Message>),
    Separator,
    Label(&'a str),
}

impl<'a, Message> From<MenuItem<'a, Message>> for MenuEntry<'a, Message> {
    fn from(item: MenuItem<'a, Message>) -> Self {
        Self::Item(item)
    }
}

pub(crate) fn menu_panel_with_width<'a, Message: 'a>(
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
    container(list)
        .padding(Padding {
            top: 4.0,
            bottom: 4.0,
            left: 0.0,
            right: 0.0,
        })
        .width(Length::Fixed(width))
        .max_height(MENU_MAX_HEIGHT)
        .style(menu_panel_style(*p))
        .into()
}

pub fn dropdown_menu<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    open: bool,
    entries: Vec<MenuEntry<'a, Message>>,
    on_dismiss: Message,
    align: AnchorAlign,
    p: &Palette,
) -> Element<'a, Message> {
    dropdown_menu_with_width(trigger, open, entries, on_dismiss, align, MENU_WIDTH, p)
}

pub fn dropdown_menu_with_width<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    open: bool,
    entries: Vec<MenuEntry<'a, Message>>,
    on_dismiss: Message,
    align: AnchorAlign,
    width: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let base_palette = *p;
    let popup_builder = move |popup_p: &Palette| {
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(entries.len());
        for entry in entries.iter() {
            match entry {
                MenuEntry::Item(item) => rows.push(item_row(item.clone(), popup_p)),
                MenuEntry::Label(label) => {
                    rows.push(
                        container(
                            text(*label)
                                .size(FONT_XS)
                                .font(theme::font(Weight::Medium))
                                .color(popup_p.muted_foreground),
                        )
                        .padding(Padding {
                            top: 4.0,
                            bottom: 4.0,
                            left: SPACE_1_5,
                            right: SPACE_1_5,
                        })
                        .width(Length::Fill)
                        .into(),
                    );
                }
                MenuEntry::Separator => {
                    let line = container(space())
                        .width(Length::Fill)
                        .height(Length::Fixed(1.0))
                        .style(divider_style(*popup_p));
                    rows.push(
                        container(line)
                            .padding(Padding::from([4, 0]))
                            .width(Length::Fill)
                            .into(),
                    );
                }
            }
        }
        menu_panel_with_width(rows, width, popup_p)
    };
    Anchored::new(trigger, base_palette, popup_builder, open, Some(on_dismiss))
        .align(align)
        .gap(4.0)
        .into()
}
