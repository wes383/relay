//! Canonical menu item lists shared by rendering and keyboard navigation.

use super::menu_scope::MenuScope;
use super::{Message, RelayApp, ToolbarMenu};
use crate::logic::workspace_data::{
    GroupBy, NavId, get_completed_sort_options, get_group_by_options, get_sort_options,
};
use crate::strings::messages;
use crate::ui::icons::Icon;
use crate::ui::overlay::{MenuEntry, MenuItem};

impl RelayApp {
    pub fn list_menu_entries(&self, list_id: &str) -> Vec<MenuEntry<'static, Message>> {
        let m = messages(self.settings.locale);
        let h = |row: usize| self.menu_highlight(MenuScope::ListMenu) == Some(row);
        let can_delete = self.data.lists.len() > 1;
        let mut delete = MenuItem::new(
            m.sidebar.delete_list,
            Message::RequestDeleteList(list_id.to_owned()),
        )
        .icon(Icon::Trash2)
        .destructive()
        .highlighted(h(1));
        if !can_delete {
            delete = delete.disabled();
        }
        vec![
            MenuEntry::Item(
                MenuItem::new(
                    m.sidebar.rename_and_icon,
                    Message::EditList(list_id.to_owned()),
                )
                .icon(Icon::Pencil)
                .highlighted(h(0)),
            ),
            MenuEntry::Item(delete),
        ]
    }

    pub fn inspector_menu_entries(&self) -> Vec<MenuEntry<'static, Message>> {
        let m = messages(self.settings.locale);
        vec![
            MenuEntry::Item(
                MenuItem::new(m.common.edit_task, Message::EditSelectedTask)
                    .icon(Icon::Pencil)
                    .highlighted(self.menu_highlight(MenuScope::InspectorMenu) == Some(0)),
            ),
            MenuEntry::Separator,
            MenuEntry::Item(
                MenuItem::new(m.common.delete_task, Message::RequestDeleteTask)
                    .icon(Icon::Trash2)
                    .destructive()
                    .highlighted(self.menu_highlight(MenuScope::InspectorMenu) == Some(2)),
            ),
        ]
    }

    /// Canonical toolbar option entries (without header label so indices are stable).
    pub fn toolbar_menu_entries(&self, menu: ToolbarMenu) -> Vec<MenuEntry<'static, Message>> {
        let list_id = self.active_list_id.as_deref();
        let is_specific_list_view = list_id.is_some();
        let is_completed_view =
            crate::logic::workspace_view::is_list_only(self.active_nav, list_id);
        let today_view = crate::logic::workspace_view::is_today_view(self.active_nav, list_id);
        let grouping_enabled =
            is_specific_list_view || self.active_nav == NavId::MyTasks || today_view;
        let effective_group_by =
            if grouping_enabled && !(is_specific_list_view && self.group_by == GroupBy::List) {
                self.group_by
            } else {
                GroupBy::Time
            };
        let active_sort_by = if is_completed_view {
            self.completed_sort_by
        } else {
            self.sort_by
        };
        let locale = self.settings.locale;
        let (scope, items) = match menu {
            ToolbarMenu::Group => (
                MenuScope::ToolbarGroup,
                get_group_by_options(locale)
                    .into_iter()
                    .filter(|option| !(is_specific_list_view && option.id == GroupBy::List))
                    .map(|option| {
                        MenuItem::new(option.label, Message::SelectGroupBy(option.id))
                            .checked(option.id == effective_group_by)
                    })
                    .collect::<Vec<_>>(),
            ),
            ToolbarMenu::Sort => {
                let options = if is_completed_view {
                    get_completed_sort_options(locale)
                } else {
                    get_sort_options(locale)
                };
                (
                    MenuScope::ToolbarSort,
                    options
                        .into_iter()
                        .map(|option| {
                            MenuItem::new(option.label, Message::SelectSort(option.id))
                                .checked(option.id == active_sort_by)
                        })
                        .collect::<Vec<_>>(),
                )
            }
        };
        items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                MenuEntry::Item(item.highlighted(self.menu_highlight(scope) == Some(index)))
            })
            .collect()
    }
}
