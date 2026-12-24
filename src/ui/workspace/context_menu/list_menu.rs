//! Sidebar list context menu: rename and delete actions.

use iced::Element;

use super::items::{self, ItemVariant};
use crate::app::{ContextMenuAction, MenuScope, Message, RelayApp};
use crate::logic::context_menu::LIST_MENU_WIDTH;
use crate::strings::Messages;
use crate::theme::Palette;
use crate::ui::icons::Icon;

pub(super) fn build<'a>(
    app: &'a RelayApp,
    list_id: &str,
    m: &'static Messages,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    if !app.data.lists.iter().any(|list| list.id == list_id) {
        return None;
    }
    let can_delete = app.data.lists.len() > 1;
    let rename = items::plain_item(
        m.sidebar.rename_and_icon,
        Some(Icon::Pencil),
        ItemVariant::Default,
        items::ItemFlags {
            disabled: false,
            close_submenu: false,
            highlighted: app.menu_highlight(MenuScope::ContextMain) == Some(0),
        },
        Message::ContextMenuAction(ContextMenuAction::RenameList(list_id.to_owned())),
        p,
    );
    let delete = items::plain_item(
        m.sidebar.delete_list,
        Some(Icon::Trash2),
        ItemVariant::Destructive,
        items::ItemFlags {
            disabled: !can_delete,
            close_submenu: false,
            highlighted: app.menu_highlight(MenuScope::ContextMain) == Some(1),
        },
        Message::ContextMenuAction(ContextMenuAction::DeleteList(list_id.to_owned())),
        p,
    );
    Some(items::menu_panel(vec![rename, delete], LIST_MENU_WIDTH, p))
}
