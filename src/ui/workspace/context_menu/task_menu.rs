//! Task context menu: quick actions plus priority and list submenus.

use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::{container, row, space, text};
use iced::{Background, Border, Color, Element, Length};

use super::items::{self, ItemVariant};
use crate::app::{ContextMenuAction, ContextSubmenuKind, MenuScope, Message, RelayApp};
use crate::logic::context_menu::{
    LIST_SUBMENU_MAX_HEIGHT, LIST_SUBMENU_WIDTH, MOVE_SUBMENU_OFFSET, PRIORITY_SUBMENU_OFFSET,
    PRIORITY_SUBMENU_WIDTH, TASK_MENU_WIDTH,
};
use crate::logic::workspace_data::{Task, TaskPriority, get_priority_options};
use crate::strings::Messages;
use crate::theme::{self, Palette};
use crate::ui::controls::ellipsis_text;
use crate::ui::icons::{Icon, icon};

pub(super) struct MenuBuild<'a> {
    pub menu: Element<'a, Message>,
    pub submenu: Option<Element<'a, Message>>,
    pub submenu_offset: f32,
}

fn priority_dot_color(priority: TaskPriority, p: &Palette) -> Color {
    match priority {
        TaskPriority::P1 => p.p1,
        TaskPriority::P2 => p.p2,
        TaskPriority::P3 => p.p3,
        TaskPriority::P4 => p.ink.c500,
    }
}

pub(super) fn build<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
) -> MenuBuild<'a> {
    let task_id = task.id.clone();
    let main_highlighted = |row: usize| app.menu_highlight(MenuScope::ContextMain) == Some(row);
    let (done_label, done_icon) = if task.done {
        (m.common.mark_incomplete, Icon::Circle)
    } else {
        (m.common.mark_complete, Icon::CircleCheck)
    };
    let toggle = items::plain_item(
        done_label,
        Some(done_icon),
        ItemVariant::Default,
        items::ItemFlags {
            disabled: false,
            close_submenu: true,
            highlighted: main_highlighted(0),
        },
        Message::ContextMenuAction(ContextMenuAction::ToggleTask(task_id.clone())),
        p,
    );
    let edit = items::plain_item(
        m.common.edit_task,
        Some(Icon::Pencil),
        ItemVariant::Default,
        items::ItemFlags {
            disabled: false,
            close_submenu: true,
            highlighted: main_highlighted(1),
        },
        Message::ContextMenuAction(ContextMenuAction::EditTask(task_id.clone())),
        p,
    );
    let open = app.context_menu().and_then(|state| state.open_submenu);
    let priority_trigger = items::submenu_trigger(
        m.inspector.priority,
        Icon::Flag,
        ContextSubmenuKind::Priority,
        open == Some(ContextSubmenuKind::Priority),
        main_highlighted(3),
        p,
    );
    let move_trigger = items::submenu_trigger(
        m.context_menu.move_to_list,
        Icon::FolderInput,
        ContextSubmenuKind::MoveToList,
        open == Some(ContextSubmenuKind::MoveToList),
        main_highlighted(4),
        p,
    );
    let delete = items::plain_item(
        m.common.delete_task,
        Some(Icon::Trash2),
        ItemVariant::Destructive,
        items::ItemFlags {
            disabled: false,
            close_submenu: true,
            highlighted: main_highlighted(6),
        },
        Message::ContextMenuAction(ContextMenuAction::DeleteTask(task_id)),
        p,
    );
    let menu = items::menu_panel(
        vec![
            toggle,
            edit,
            items::menu_separator(p),
            priority_trigger,
            move_trigger,
            items::menu_separator(p),
            delete,
        ],
        TASK_MENU_WIDTH,
        p,
    );

    let (submenu, submenu_offset) = match open {
        Some(ContextSubmenuKind::Priority) => (
            Some(priority_submenu(app, task, m, p)),
            PRIORITY_SUBMENU_OFFSET,
        ),
        Some(ContextSubmenuKind::MoveToList) => {
            (Some(list_submenu(app, task, m, p)), MOVE_SUBMENU_OFFSET)
        }
        None => (None, 0.0),
    };
    MenuBuild {
        menu,
        submenu,
        submenu_offset,
    }
}

fn priority_submenu<'a>(
    app: &'a RelayApp,
    task: &Task,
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
        let selected = task.priority == option.id;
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
        let mut parts: Vec<Element<'a, Message>> = vec![
            dot.into(),
            container(label_block).width(Length::Fill).clip(true).into(),
        ];
        if selected {
            parts.push(icon(Icon::Check, 14.0, palette.ink.c950));
        }
        let content = row(parts)
            .spacing(8.0)
            .align_y(Vertical::Center)
            .width(Length::Fill);
        let button = items::item_button(
            content.into(),
            ItemVariant::Default,
            false,
            highlighted,
            Message::ContextMenuAction(ContextMenuAction::SetPriority(task.id.clone(), option.id)),
            p,
        );
        children.push(items::item_frame(button));
    }
    items::menu_panel(children, PRIORITY_SUBMENU_WIDTH, p)
}

fn list_submenu<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
    let mut children: Vec<Element<'a, Message>> =
        vec![items::menu_label(m.context_menu.choose_list, p)];
    if app.data.lists.is_empty() {
        children.push(items::plain_item(
            m.context_menu.no_lists,
            None,
            ItemVariant::Default,
            items::ItemFlags {
                disabled: true,
                close_submenu: false,
                highlighted: false,
            },
            Message::ContextMenuClose,
            p,
        ));
    } else {
        for (index, list) in app.data.lists.iter().enumerate() {
            let selected = task.list_id == list.id;
            let highlighted = app.menu_highlight(MenuScope::ContextSubmenu) == Some(index + 1);
            let mut parts: Vec<Element<'a, Message>> = vec![
                icon(list.icon.icon(), 13.0, p.ink.c700),
                container(ellipsis_text(
                    list.name.clone(),
                    12.0,
                    theme::font(Weight::Normal),
                    p.ink.c900,
                ))
                .width(Length::Fill)
                .clip(true)
                .into(),
            ];
            if selected {
                parts.push(icon(Icon::Check, 14.0, p.ink.c950));
            }
            let content = row(parts)
                .spacing(8.0)
                .align_y(Vertical::Center)
                .width(Length::Fill);
            let button = items::item_button(
                content.into(),
                ItemVariant::Default,
                false,
                highlighted,
                Message::ContextMenuAction(ContextMenuAction::MoveToList(
                    task.id.clone(),
                    list.id.clone(),
                )),
                p,
            );
            children.push(items::item_frame(button));
        }
    }
    items::scroll_menu_panel(children, LIST_SUBMENU_WIDTH, LIST_SUBMENU_MAX_HEIGHT, p)
}
