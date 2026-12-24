//! Right-click triggers and full-window context menu layer assembly.

mod items;
mod list_menu;
mod task_menu;

use iced::Element;

use crate::app::{ContextMenuTarget, Message, RelayApp};
use crate::strings::messages;
use crate::theme::Palette;
use crate::ui::controls::right_click_area;

/// Wraps a task surface so right-clicking it opens the task context menu.
pub(super) fn task_context_trigger<'a>(
    task_id: &str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let task_id = task_id.to_owned();
    right_click_area(content, move |position| Message::ContextMenuOpenTask {
        task_id: task_id.clone(),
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
    match &state.target {
        ContextMenuTarget::Task(task_id) => {
            let task = app.data.tasks.iter().find(|task| &task.id == task_id)?;
            let built = task_menu::build(app, task, m, p);
            Some(crate::ui::overlay::context_menu_layer(
                built.menu,
                built.submenu,
                state.position,
                built.submenu_offset,
                Message::ContextMenuClose,
                motion.progress,
                motion.closing,
            ))
        }
        ContextMenuTarget::List(list_id) => {
            let menu = list_menu::build(app, list_id, m, p)?;
            Some(crate::ui::overlay::context_menu_layer(
                menu,
                None,
                state.position,
                0.0,
                Message::ContextMenuClose,
                motion.progress,
                motion.closing,
            ))
        }
    }
}
