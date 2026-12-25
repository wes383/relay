//! Overlay trigger section of the Gallery page.

use iced::alignment::Vertical;
use iced::widget::{Row, column, row};
use iced::{Element, Length};

use super::Message;
use super::controls::section;
use super::overlays::popover_content;
use super::state::{Gallery, MenuAction};
use crate::strings::{GalleryMessages, Messages};
use crate::theme::Palette;
use crate::ui::controls::{ButtonSize, ButtonVariant, button};
use crate::ui::icons::Icon;
use crate::ui::overlay::{
    AnchorAlign, MenuEntry, MenuItem, SelectConfig, SelectEvents, dropdown_menu, popover, select,
};

fn trigger<'a>(label: &'a str, message: Message, p: &Palette) -> Element<'a, Message> {
    button(
        label,
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(message),
        p,
    )
}

fn menu_entries<'a>(m: &'a Messages, g: &'a GalleryMessages) -> Vec<MenuEntry<'a, Message>> {
    vec![
        MenuEntry::Label(m.inspector.more_actions),
        MenuEntry::Item(
            MenuItem::new(m.common.edit_task, Message::MenuAction(MenuAction::Edit))
                .icon(Icon::Pencil)
                .shortcut(g.menu_shortcut_edit),
        ),
        MenuEntry::Item(
            MenuItem::new(
                m.common.mark_complete,
                Message::MenuAction(MenuAction::Complete),
            )
            .icon(Icon::Check),
        ),
        MenuEntry::Separator,
        MenuEntry::Item(
            MenuItem::new(g.menu_disabled, Message::Nothing)
                .icon(Icon::Star)
                .disabled(),
        ),
        MenuEntry::Item(
            MenuItem::new(
                m.common.delete_task,
                Message::MenuAction(MenuAction::Delete),
            )
            .icon(Icon::Trash2)
            .destructive(),
        ),
    ]
}

fn long_menu_entries<'a>(m: &'a Messages, g: &'a GalleryMessages) -> Vec<MenuEntry<'a, Message>> {
    let mut entries = vec![MenuEntry::Label(m.inspector.more_actions)];
    for (index, label) in g.long_menu_items.iter().enumerate() {
        if index == 10 {
            entries.push(MenuEntry::Separator);
        }
        entries.push(MenuEntry::Item(MenuItem::new(
            label,
            Message::CloseLongDropdown,
        )));
    }
    entries
}

pub(super) fn overlays_section<'a>(
    app: &'a Gallery,
    g: &'a GalleryMessages,
    m: &'a Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let first_row = row![
        trigger(g.open_dialog, Message::OpenDialog, p),
        trigger(g.open_long_dialog, Message::OpenLongDialog, p),
        trigger(g.open_alert, Message::OpenAlert, p),
        trigger(g.open_sheet, Message::OpenSheet, p),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let popover_trigger = trigger(g.open_popover, Message::OpenPopover, p);
    let popover_body = popover_content(g, p);
    let popover_el = popover(
        popover_trigger,
        popover_body,
        app.popover_open,
        Message::ClosePopover,
        AnchorAlign::Start,
        p,
    );

    let dropdown_trigger = trigger(g.open_dropdown, Message::OpenDropdown, p);
    let dropdown_el = dropdown_menu(
        dropdown_trigger,
        app.dropdown_open,
        menu_entries(m, g),
        Message::CloseDropdown,
        AnchorAlign::Start,
        p,
    );

    let long_dropdown_trigger = trigger(g.open_long_dropdown, Message::OpenLongDropdown, p);
    let long_dropdown_el = dropdown_menu(
        long_dropdown_trigger,
        app.long_dropdown_open,
        long_menu_entries(m, g),
        Message::CloseLongDropdown,
        AnchorAlign::Start,
        p,
    );

    let select_el = select(
        g.select_placeholder,
        app.select_options.clone(),
        app.select_filter.as_ref(),
        SelectConfig::new(
            app.select_open,
            SelectEvents {
                on_open: Message::OpenSelect,
                on_dismiss: Message::CloseSelect,
            },
            Length::Shrink,
            208.0,
        ),
        Message::SelectFilter,
        p,
        1.0,
    );

    let toast_button = trigger(g.show_toast, Message::ShowToast, p);
    let second_row = Row::with_children(vec![
        popover_el,
        dropdown_el,
        long_dropdown_el,
        select_el,
        toast_button,
    ])
    .spacing(8)
    .align_y(Vertical::Center);

    let body = column![first_row, second_row].spacing(12).into();
    section(g.section_overlays, body, p)
}
