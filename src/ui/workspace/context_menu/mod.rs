//! Right-click triggers and full-window context menu layer assembly.

mod items;
mod list_menu;
mod task_menu;

use iced::{Element, Point};

use crate::app::{ContextMenuTarget, Message, RelayApp};
use crate::logic::titlebar::workspace_layer_point;
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::right_click_area;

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
    let motion = app.context_menu_motion();
    let m = messages(app.settings.locale);
    // Fade the whole menu (surface, content, and elevation) with the open
    // transition; at progress 1.0 this is the untouched base palette.
    let menu_p = crate::theme::faded(p, motion.progress);
    // Cursor positions arrive in window space, while this layer starts below
    // the custom title bar; convert so the menu lands on the pointer.
    let anchor = workspace_layer_point(state.position.x, state.position.y);
    let anchor = Point::new(anchor.0, anchor.1);
    match &state.target {
        ContextMenuTarget::Task(task_id) => {
            let task = app.data.tasks.iter().find(|task| &task.id == task_id)?;
            let built = task_menu::build(app, task, m, &menu_p);
            Some(crate::ui::overlay::context_menu_layer(
                built.menu,
                built.submenu,
                anchor,
                built.submenu_offset,
                Message::ContextMenuClose,
                motion.progress,
                motion.closing,
            ))
        }
        ContextMenuTarget::List(list_id) => {
            let menu = list_menu::build(app, list_id, m, &menu_p)?;
            Some(crate::ui::overlay::context_menu_layer(
                menu,
                None,
                anchor,
                0.0,
                Message::ContextMenuClose,
                motion.progress,
                motion.closing,
            ))
        }
    }
}
