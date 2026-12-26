//! Task context menu main panel and submenu dispatch.

use iced::Element;
use iced::widget::space;

use super::items::{self, ItemVariant};
use super::task_submenus;
use crate::app::{ContextMenuAction, ContextSubmenuKind, MenuScope, Message, RelayApp};
use crate::logic::context_menu::{
    LIST_SUBMENU_KEY, PRIORITY_SUBMENU_KEY, REMINDER_SUBMENU_KEY, TASK_MENU_WIDTH,
};
use crate::logic::workspace_data::Task;
use crate::strings::Messages;
use crate::theme::Palette;
use crate::ui::icons::Icon;

pub(super) fn build_main<'a>(
    app: &'a RelayApp,
    task: &Task,
    m: &'static Messages,
    p: &Palette,
) -> Element<'a, Message> {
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
    let reminder_trigger = items::submenu_trigger(
        m.reminder.label,
        Icon::Clock,
        ContextSubmenuKind::Reminder,
        open == Some(ContextSubmenuKind::Reminder),
        main_highlighted(4),
        p,
    );
    let move_trigger = items::submenu_trigger(
        m.context_menu.move_to_list,
        Icon::FolderInput,
        ContextSubmenuKind::MoveToList,
        open == Some(ContextSubmenuKind::MoveToList),
        main_highlighted(5),
        p,
    );
    let delete = items::plain_item(
        m.common.delete_task,
        Some(Icon::Trash2),
        ItemVariant::Destructive,
        items::ItemFlags {
            disabled: false,
            close_submenu: true,
            highlighted: main_highlighted(7),
        },
        Message::ContextMenuAction(ContextMenuAction::DeleteTask(task_id)),
        p,
    );
    items::menu_panel(
        vec![
            toggle,
            edit,
            items::menu_separator(p),
            priority_trigger,
            reminder_trigger,
            move_trigger,
            items::menu_separator(p),
            delete,
        ],
        TASK_MENU_WIDTH,
        p,
    )
}

pub(super) fn build_submenu<'a>(
    app: &'a RelayApp,
    task_id: &str,
    m: &'static Messages,
    key: u8,
    p: &Palette,
) -> Element<'a, Message> {
    let Some(task) = app.data.tasks.iter().find(|task| task.id == task_id) else {
        return space().into();
    };
    match key {
        PRIORITY_SUBMENU_KEY => task_submenus::priority_submenu(app, task, m, p),
        REMINDER_SUBMENU_KEY => task_submenus::reminder_submenu(app, task, m, p),
        LIST_SUBMENU_KEY => task_submenus::list_submenu(app, task, m, p),
        _ => space().into(),
    }
}
