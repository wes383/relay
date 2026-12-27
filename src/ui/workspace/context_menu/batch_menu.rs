//! Batch selection "more" menu: priority, reminder presets, and move-to-list.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, row, space, text};
use iced::{Background, Border, Element, Length};

use super::items::{self, ItemVariant};
use super::task_submenus::priority_dot_color;
use crate::app::{ContextMenuAction, ContextSubmenuKind, MenuScope, Message, RelayApp};
use crate::logic::context_menu::{
    LIST_SUBMENU_KEY, LIST_SUBMENU_MAX_HEIGHT, LIST_SUBMENU_WIDTH, PRIORITY_SUBMENU_KEY,
    PRIORITY_SUBMENU_WIDTH, REMINDER_SUBMENU_KEY, REMINDER_SUBMENU_WIDTH, TASK_MENU_WIDTH,
    reminder_menu_choices,
};
use crate::logic::reminder::task_has_due_time;
use crate::logic::workspace_data::get_priority_options;
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};

pub(super) fn build_main<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let main_highlighted = |row: usize| app.menu_highlight(MenuScope::ContextMain) == Some(row);
    let open = app.context_menu().and_then(|state| state.open_submenu);
    let priority = items::submenu_trigger(
        m.inspector.priority,
        Icon::Flag,
        ContextSubmenuKind::Priority,
        open == Some(ContextSubmenuKind::Priority),
        main_highlighted(0),
        p,
    );
    let reminder = items::submenu_trigger(
        m.reminder.label,
        Icon::Clock,
        ContextSubmenuKind::Reminder,
        open == Some(ContextSubmenuKind::Reminder),
        main_highlighted(1),
        p,
    );
    let move_to_list = items::submenu_trigger(
        m.context_menu.move_to_list,
        Icon::FolderInput,
        ContextSubmenuKind::MoveToList,
        open == Some(ContextSubmenuKind::MoveToList),
        main_highlighted(2),
        p,
    );
    items::menu_panel(vec![priority, reminder, move_to_list], TASK_MENU_WIDTH, p)
}

pub(super) fn build_submenu<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    key: u8,
    p: &Palette,
) -> Element<'a, Message> {
    if key == PRIORITY_SUBMENU_KEY {
        priority_submenu(app, m, p)
    } else if key == REMINDER_SUBMENU_KEY {
        reminder_submenu(app, m, p)
    } else if key == LIST_SUBMENU_KEY {
        list_submenu(app, m, p)
    } else {
        space().into()
    }
}

fn disabled_item<'a>(label: &'a str, p: &Palette) -> Element<'a, Message> {
    items::plain_item(
        label,
        None,
        ItemVariant::Default,
        items::ItemFlags {
            disabled: true,
            close_submenu: false,
            highlighted: false,
        },
        Message::ContextMenuClose,
        p,
    )
}

fn priority_submenu<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    let mut children: Vec<Element<'a, Message>> =
        vec![items::menu_label(m.context_menu.set_priority, p)];
    for (index, option) in get_priority_options(app.settings.locale)
        .into_iter()
        .enumerate()
    {
        let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
        let dot_color = priority_dot_color(option.id, &palette);
        let dot = container(space())
            .width(Length::Fixed(8.0))
            .height(Length::Fixed(8.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(dot_color)),
                border: Border::default().rounded(4.0),
                ..Default::default()
            });
        let label_block = row![
            text(option.label)
                .size(12.0)
                .line_height(1.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c900),
            text(option.description)
                .size(11.0)
                .line_height(1.5)
                .font(theme::font(Weight::Normal))
                .color(palette.ink.c700),
        ]
        .spacing(4.0)
        .align_y(Vertical::Center);
        let content = row![dot, container(label_block).width(Length::Fill).clip(true)]
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill);
        let button = items::item_button(
            content.into(),
            ItemVariant::Default,
            false,
            highlighted,
            Message::ContextMenuAction(ContextMenuAction::BatchSetPriority(option.id)),
            p,
        );
        children.push(items::item_frame(button));
    }
    items::menu_panel(children, PRIORITY_SUBMENU_WIDTH, p)
}

fn reminder_submenu<'a>(
    app: &'a RelayApp,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let mut children: Vec<Element<'a, Message>> = vec![items::menu_label(m.reminder.label, p)];
    let any_due = app
        .data
        .tasks
        .iter()
        .filter(|task| app.is_batch_selected(&task.id))
        .any(task_has_due_time);
    if !any_due {
        children.push(disabled_item(m.reminder.needs_time, p));
        return items::menu_panel(children, REMINDER_SUBMENU_WIDTH, p);
    }
    for (index, (lead, label)) in reminder_menu_choices(app.settings.locale)
        .into_iter()
        .enumerate()
    {
        let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
        let content = row![
            container(
                text(label)
                    .size(12.0)
                    .line_height(1.5)
                    .font(theme::font(Weight::Medium))
                    .color(p.ink.c900),
            )
            .width(Length::Fill)
            .clip(true)
        ]
        .spacing(8.0)
        .align_y(Vertical::Center)
        .width(Length::Fill);
        let button = items::item_button(
            content.into(),
            ItemVariant::Default,
            false,
            highlighted,
            Message::ContextMenuAction(ContextMenuAction::BatchSetReminder(lead)),
            p,
        );
        children.push(items::item_frame(button));
    }
    items::scroll_menu_panel(children, REMINDER_SUBMENU_WIDTH, LIST_SUBMENU_MAX_HEIGHT, p)
}

fn list_submenu<'a>(app: &'a RelayApp, m: &'static Messages, p: &Palette) -> Element<'a, Message> {
    let mut children: Vec<Element<'a, Message>> =
        vec![items::menu_label(m.context_menu.choose_list, p)];
    if app.data.lists.is_empty() {
        children.push(disabled_item(m.context_menu.no_lists, p));
    } else {
        for (index, list) in app.data.lists.iter().enumerate() {
            let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
            let content = row![
                icon(list.icon.icon(), 13.0, p.ink.c700),
                container(ellipsis_text(
                    list.name.clone(),
                    12.0,
                    theme::font(Weight::Normal),
                    p.ink.c900,
                ))
                .width(Length::Fill)
                .clip(true),
            ]
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill);
            let button = items::item_button(
                content.into(),
                ItemVariant::Default,
                false,
                highlighted,
                Message::ContextMenuAction(ContextMenuAction::BatchMoveToList(list.id.clone())),
                p,
            );
            children.push(items::item_frame(button));
        }
    }
    items::scroll_menu_panel(children, LIST_SUBMENU_WIDTH, LIST_SUBMENU_MAX_HEIGHT, p)
}
