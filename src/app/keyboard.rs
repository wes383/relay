//! Directional menu roving, typeahead, context submenu keys, and sidebar focus.

use super::animation::OverlayKind;
use super::menu_scope::MenuScope;
use super::{Message, RelayApp};
use crate::logic::keyboard::{move_enabled, next_typeahead_buffer, typeahead_index};
use crate::logic::workspace_data::{NavId, get_workspace_nav};
use iced::Task;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarFocusTarget {
    Nav(NavId),
    List(String),
}

#[derive(Debug, Clone, Default)]
pub struct MenuNavState {
    pub scope: Option<MenuScope>,
    pub index: Option<usize>,
    pub context_main_index: Option<usize>,
    pub context_submenu_index: Option<usize>,
    pub typeahead: String,
    pub typeahead_at_ms: Option<i64>,
}

impl RelayApp {
    pub fn menu_highlight(&self, scope: MenuScope) -> Option<usize> {
        match scope {
            MenuScope::ContextMain => self.menu_nav.context_main_index,
            MenuScope::ContextSubmenu => self.menu_nav.context_submenu_index,
            _ if self.menu_nav.scope == Some(scope) => self.menu_nav.index,
            _ => None,
        }
    }

    fn set_menu_index(&mut self, scope: MenuScope, index: Option<usize>) {
        match scope {
            MenuScope::ContextMain => self.menu_nav.context_main_index = index,
            MenuScope::ContextSubmenu => self.menu_nav.context_submenu_index = index,
            _ => {
                self.menu_nav.scope = Some(scope);
                self.menu_nav.index = index;
            }
        }
    }

    pub fn sidebar_focus_visible(&self, target: &SidebarFocusTarget) -> bool {
        self.keyboard_modality && self.sidebar_focus.as_ref() == Some(target)
    }

    pub(crate) fn palette_keys_active(&self) -> bool {
        self.command_palette.is_some()
            && !self.animations.overlay_closing(OverlayKind::CommandPalette)
    }

    pub(super) fn handle_menu_move(&mut self, delta: i32) -> Task<Message> {
        self.keyboard_modality = true;
        if self.palette_keys_active() {
            return self.move_command_palette_selection(delta);
        }
        if let Some(scope) = self.active_menu_scope() {
            let rows = self.menu_rows(scope);
            let current = self.menu_highlight(scope).or(rows.selected);
            let next = move_enabled(&rows.enabled, current, delta);
            self.set_menu_index(scope, next);
            return Task::none();
        }
        if self.sidebar_focus.is_some() {
            self.step_sidebar_focus(delta);
        }
        Task::none()
    }

    pub(super) fn handle_menu_horizontal(&mut self, delta: i32) {
        self.keyboard_modality = true;
        if delta < 0 {
            if self
                .context_menu
                .as_ref()
                .and_then(|state| state.open_submenu)
                .is_some()
            {
                self.set_context_submenu(None);
            }
            return;
        }
        if delta > 0
            && self.active_menu_scope() == Some(MenuScope::ContextMain)
            && let Some(submenu) = self.highlighted_context_submenu_trigger()
        {
            self.open_context_submenu_with_highlight(submenu);
        }
    }

    pub(super) fn handle_menu_activate(&mut self) -> Task<Message> {
        self.keyboard_modality = true;
        if self.palette_keys_active() {
            return self.submit_command_palette();
        }
        if let Some(scope) = self.active_menu_scope() {
            let rows = self.menu_rows(scope);
            let index = self
                .menu_highlight(scope)
                .or_else(|| move_enabled(&rows.enabled, rows.selected, 1));
            if scope == MenuScope::ContextMain
                && let Some(submenu) = self.submenu_for_main_row(index)
            {
                self.open_context_submenu_with_highlight(submenu);
                return Task::none();
            }
            if let Some(message) = index.and_then(|i| rows.messages.get(i)).cloned().flatten() {
                return Task::done(message);
            }
            return Task::none();
        }
        if self.sidebar_focus.is_some() {
            return self.activate_sidebar_focus();
        }
        Task::none()
    }

    pub(super) fn handle_menu_typeahead(&mut self, typed: char) -> Task<Message> {
        self.keyboard_modality = true;
        if let Some(scope) = self.active_menu_scope() {
            let rows = self.menu_rows(scope);
            let now = self.now_millis();
            let elapsed = self
                .menu_nav
                .typeahead_at_ms
                .map(|last| now - last)
                .unwrap_or(-1);
            self.menu_nav.typeahead =
                next_typeahead_buffer(&self.menu_nav.typeahead, typed, elapsed);
            self.menu_nav.typeahead_at_ms = Some(now);

            let slots: Vec<(usize, &str)> = rows
                .enabled
                .iter()
                .enumerate()
                .filter(|(index, _)| rows.enabled[*index])
                .map(|(index, _)| (index, rows.labels[index].as_str()))
                .collect();
            let next =
                typeahead_index(&slots, &self.menu_nav.typeahead, self.menu_highlight(scope));
            if next.is_some() {
                self.set_menu_index(scope, next);
            }
            return Task::none();
        }
        // 'c' opens the quick-add bar only when no menu or modal consumes keys.
        if typed.eq_ignore_ascii_case(&'c')
            && !self.modal_open()
            && self.command_palette.is_none()
            && self.context_menu.is_none()
            && self.active_menu_scope().is_none()
        {
            return self.open_quick_add();
        }
        Task::none()
    }

    pub(super) fn handle_menu_context_key(&mut self) {
        self.keyboard_modality = true;
        if self.active_menu_scope().is_some() || self.palette_keys_active() || self.modal_open() {
            return;
        }
        if let Some(SidebarFocusTarget::List(list_id)) = self.sidebar_focus.clone() {
            self.toolbar_menu = None;
            self.list_menu_open = Some(list_id);
        }
    }

    pub(crate) fn step_sidebar_focus_or_enter(&mut self, backwards: bool) {
        self.keyboard_modality = true;
        let delta = if backwards { -1 } else { 1 };
        if self.sidebar_focus.is_none() {
            let order = self.sidebar_focus_order();
            if order.is_empty() {
                return;
            }
            self.sidebar_focus = Some(if backwards {
                order[order.len() - 1].clone()
            } else {
                order[0].clone()
            });
            return;
        }
        self.step_sidebar_focus(delta);
    }

    fn step_sidebar_focus(&mut self, delta: i32) {
        let order = self.sidebar_focus_order();
        let enabled = vec![true; order.len()];
        let current = self
            .sidebar_focus
            .as_ref()
            .and_then(|focus| order.iter().position(|item| item == focus));
        if let Some(next) = move_enabled(&enabled, current, delta) {
            self.sidebar_focus = Some(order[next].clone());
        }
    }

    fn sidebar_focus_order(&self) -> Vec<SidebarFocusTarget> {
        let mut order: Vec<SidebarFocusTarget> = get_workspace_nav(self.settings.locale)
            .into_iter()
            .map(|item| SidebarFocusTarget::Nav(item.id))
            .collect();
        if !self.lists_collapsed || self.mobile_nav_open() {
            order.extend(
                self.sidebar_display_lists()
                    .into_iter()
                    .map(|list| SidebarFocusTarget::List(list.id.clone())),
            );
        }
        order
    }

    fn activate_sidebar_focus(&mut self) -> Task<Message> {
        match self.sidebar_focus.clone() {
            Some(SidebarFocusTarget::Nav(nav)) => {
                self.select_nav(nav);
                self.scroll_timeline_to_focus()
            }
            Some(SidebarFocusTarget::List(list_id)) => {
                self.select_list(&list_id);
                self.scroll_timeline_to_focus()
            }
            None => Task::none(),
        }
    }

    fn highlighted_context_submenu_trigger(&self) -> Option<super::ContextSubmenuKind> {
        self.submenu_for_main_row(self.menu_nav.context_main_index)
    }

    fn submenu_for_main_row(&self, row: Option<usize>) -> Option<super::ContextSubmenuKind> {
        let is_batch = self
            .context_menu
            .as_ref()
            .is_some_and(|state| state.target == super::ContextMenuTarget::Batch);
        if is_batch {
            return match row {
                Some(0) => Some(super::ContextSubmenuKind::Priority),
                Some(1) => Some(super::ContextSubmenuKind::Reminder),
                Some(2) => Some(super::ContextSubmenuKind::MoveToList),
                _ => None,
            };
        }
        match row {
            Some(3) => Some(super::ContextSubmenuKind::Priority),
            Some(4) => Some(super::ContextSubmenuKind::Reminder),
            Some(5) => Some(super::ContextSubmenuKind::MoveToList),
            _ => None,
        }
    }

    fn open_context_submenu_with_highlight(&mut self, submenu: super::ContextSubmenuKind) {
        self.set_context_submenu(Some(submenu));
        let rows = self.menu_rows(MenuScope::ContextSubmenu);
        self.menu_nav.context_submenu_index = rows
            .selected
            .or_else(|| move_enabled(&rows.enabled, None, 1));
    }
}
