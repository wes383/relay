//! Right-click triggers and full-window context menu layer assembly.

mod batch_menu;
mod items;
mod list_menu;
mod task_menu;
mod task_submenus;

use iced::widget::space;
use iced::{Element, Point};

use crate::app::{ContextSubmenuKind, Message, RelayApp};
use crate::logic::context_menu::{
    LIST_SUBMENU_KEY, PRIORITY_SUBMENU_KEY, REMINDER_SUBMENU_KEY, batch_submenu_offset_for_key,
    submenu_offset_for_key,
};
use crate::logic::titlebar::workspace_layer_point;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::right_click_area;
use crate::ui::overlay::{ContextMenuLayerProps, context_menu_layer as overlay_context_menu_layer};

/// Wraps a task surface so right-clicking it opens the task context menu.
/// Borrows the task id from the caller's data so row rendering does not clone it.
pub(super) fn task_context_trigger<'a>(
    task_id: &'a str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    right_click_area(content, move |position| Message::ContextMenuOpenTask {
        task_id: task_id.to_owned(),
        position,
    })
}

/// Wraps a sidebar list row so right-clicking it opens the list context menu.
pub(super) fn list_context_trigger<'a>(
    list_id: &str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let list_id = list_id.to_owned();
    right_click_area(content, move |position| Message::ContextMenuOpenList {
        list_id: list_id.clone(),
        position,
    })
}

pub(super) fn context_menu_layer<'a>(
    app: &'a RelayApp,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let state = app.context_menu()?;
    let m = messages(app.settings.locale);
    let anchor = workspace_layer_point(state.position.x, state.position.y);
    let anchor = Point::new(anchor.0, anchor.1);
    let open = !state.closing;
    let base_palette = *p;

    match &state.target {
        crate::app::ContextMenuTarget::Task(task_id) => {
            if !app.data.tasks.iter().any(|task| &task.id == task_id) {
                return None;
            }
            let task_id_menu = task_id.clone();
            let task_id_sub = task_id.clone();
            let submenu_key = state.open_submenu.map(|kind| match kind {
                ContextSubmenuKind::Priority => PRIORITY_SUBMENU_KEY,
                ContextSubmenuKind::Reminder => REMINDER_SUBMENU_KEY,
                ContextSubmenuKind::MoveToList => LIST_SUBMENU_KEY,
            });
            let submenu_offset = submenu_key.map_or(0.0, submenu_offset_for_key);
            let build_menu = move |menu_p: &Palette| match app
                .data
                .tasks
                .iter()
                .find(|task| task.id == task_id_menu.as_str())
            {
                Some(task) => task_menu::build_main(app, task, m, menu_p),
                None => space().into(),
            };
            let build_submenu = move |key: u8, sub_p: &Palette| {
                task_menu::build_submenu(app, &task_id_sub, m, key, sub_p)
            };
            Some(overlay_context_menu_layer(ContextMenuLayerProps {
                build_menu: Box::new(build_menu),
                submenu_key,
                build_submenu: Box::new(build_submenu),
                submenu_offset,
                palette: base_palette,
                anchor,
                placement: state.placement,
                on_dismiss: Message::ContextMenuClose,
                open,
            }))
        }
        crate::app::ContextMenuTarget::List(list_id) => {
            if !app
                .data
                .lists
                .iter()
                .any(|list| list.id == list_id.as_str())
            {
                return None;
            }
            let list_id_menu = list_id.clone();
            let build_menu = move |menu_p: &Palette| {
                list_menu::build(app, &list_id_menu, m, menu_p).unwrap_or_else(|| space().into())
            };
            Some(overlay_context_menu_layer(ContextMenuLayerProps {
                build_menu: Box::new(build_menu),
                submenu_key: None,
                build_submenu: Box::new(|_, _| space().into()),
                submenu_offset: 0.0,
                palette: base_palette,
                anchor,
                placement: state.placement,
                on_dismiss: Message::ContextMenuClose,
                open,
            }))
        }
        crate::app::ContextMenuTarget::Batch => {
            if app.batch_selected_count() == 0 {
                return None;
            }
            let submenu_key = state.open_submenu.map(|kind| match kind {
                ContextSubmenuKind::Priority => PRIORITY_SUBMENU_KEY,
                ContextSubmenuKind::Reminder => REMINDER_SUBMENU_KEY,
                ContextSubmenuKind::MoveToList => LIST_SUBMENU_KEY,
            });
            let submenu_offset = submenu_key.map_or(0.0, batch_submenu_offset_for_key);
            Some(overlay_context_menu_layer(ContextMenuLayerProps {
                build_menu: Box::new(move |menu_p| batch_menu::build_main(app, m, menu_p)),
                submenu_key,
                build_submenu: Box::new(move |key, sub_p| {
                    batch_menu::build_submenu(app, m, key, sub_p)
                }),
                submenu_offset,
                palette: base_palette,
                anchor,
                placement: state.placement,
                on_dismiss: Message::ContextMenuClose,
                open,
            }))
        }
    }
}
