use super::*;
use crate::app::animation::OverlayKind;
use crate::app::{Message, RelayApp};
use crate::logic::limits::{MAX_LIST_NAME_CHARS, clamp_chars};
use crate::logic::task_mutations::{add_list_in_place, edit_list_in_place, remove_list_in_place};
use crate::logic::workspace_data::{ListIconKey, ListMeta, NavId, TabId, new_id};
use crate::strings::messages;
use iced::Task;

impl RelayApp {
    pub(in crate::app) fn start_create_list(&mut self) -> Task<Message> {
        self.list_menu_open = None;
        self.toolbar_menu = None;
        self.mobile_nav_open = false;
        self.pending_delete_list = None;
        self.pending_confirm_delete_list = false;
        self.animations
            .cancel_overlay_close(OverlayKind::ListDialog);
        self.list_dialog = Some(ListDialogState::create());
        focus_list_name()
    }

    pub(in crate::app) fn start_edit_list(&mut self, list_id: &str) -> Task<Message> {
        self.list_menu_open = None;
        self.mobile_nav_open = false;
        let Some(list) = self.data.lists.iter().find(|list| list.id == list_id) else {
            return Task::none();
        };
        self.animations
            .cancel_overlay_close(OverlayKind::ListDialog);
        self.list_dialog = Some(ListDialogState::edit(list));
        focus_list_name()
    }

    pub(in crate::app) fn on_list_name_changed(&mut self, name: String) {
        if let Some(dialog) = self.list_dialog.as_mut() {
            dialog.name = clamp_chars(&name, MAX_LIST_NAME_CHARS);
            dialog.error = None;
        }
    }

    pub(in crate::app) fn on_list_icon_picked(&mut self, icon: ListIconKey) {
        if let Some(dialog) = self.list_dialog.as_mut() {
            dialog.icon = icon;
        }
    }

    pub(in crate::app) fn close_list_dialog(&mut self) {
        if self.list_dialog.is_some() && !self.animations.overlay_closing(OverlayKind::ListDialog) {
            self.animations.close_overlay(OverlayKind::ListDialog);
        }
    }

    pub(in crate::app) fn submit_list_dialog(&mut self) {
        if self.animations.overlay_closing(OverlayKind::ListDialog) {
            return;
        }
        let Some(dialog) = self.list_dialog.as_ref() else {
            return;
        };
        let name = dialog.name.trim().to_owned();
        if name.is_empty() {
            if let Some(dialog) = self.list_dialog.as_mut() {
                dialog.error = Some(
                    messages(self.settings.locale)
                        .dialogs
                        .list_name_required_error,
                );
            }
            return;
        }
        let mode = dialog.mode;
        let list_id = dialog.list_id.clone();
        let icon = dialog.icon;

        match mode {
            ListDialogMode::Create => {
                let id = new_id("list");
                add_list_in_place(
                    &mut self.data,
                    ListMeta {
                        id: id.clone(),
                        name,
                        icon,
                    },
                );
                self.active_nav = NavId::MyTasks;
                self.active_list_id = Some(id);
                self.active_tab = TabId::All;
                self.selected_task_id = None;
                self.record_navigation();
                self.mark_dirty();
            }
            ListDialogMode::Edit => {
                let Some(target_id) = list_id.as_deref() else {
                    self.close_list_dialog();
                    return;
                };
                if edit_list_in_place(&mut self.data, target_id, &name, icon) {
                    self.mark_dirty();
                }
            }
        }
        self.close_list_dialog();
    }

    pub(in crate::app) fn toggle_list_menu(&mut self, list_id: &str) {
        if self.list_menu_open.as_deref() == Some(list_id) {
            self.list_menu_open = None;
        } else {
            self.toolbar_menu = None;
            self.list_menu_open = Some(list_id.to_owned());
        }
    }

    pub(in crate::app) fn close_list_menu(&mut self) {
        self.list_menu_open = None;
    }

    pub(in crate::app) fn request_delete_list(&mut self, list_id: &str) {
        self.list_menu_open = None;
        self.mobile_nav_open = false;
        if self.data.lists.len() <= 1 || !self.data.lists.iter().any(|list| list.id == list_id) {
            return;
        }
        self.animations
            .cancel_overlay_close(OverlayKind::DeleteListDialog);
        self.pending_confirm_delete_list = false;
        self.pending_delete_list = Some(list_id.to_owned());
    }

    pub(in crate::app) fn cancel_delete_list(&mut self) {
        if self
            .animations
            .overlay_closing(OverlayKind::DeleteListDialog)
            || self.pending_delete_list.is_none()
        {
            return;
        }
        self.animations.close_overlay(OverlayKind::DeleteListDialog);
    }

    pub(in crate::app) fn confirm_delete_list(&mut self) {
        if self
            .animations
            .overlay_closing(OverlayKind::DeleteListDialog)
            || self.pending_delete_list.is_none()
        {
            return;
        }
        self.pending_confirm_delete_list = true;
        self.animations.close_overlay(OverlayKind::DeleteListDialog);
    }

    pub(in crate::app) fn perform_delete_list(&mut self) {
        let Some(target_id) = self.pending_delete_list.take() else {
            return;
        };
        let removed_selected = self
            .selected_task_id
            .as_deref()
            .and_then(|selected_id| self.data.tasks.iter().find(|task| task.id == selected_id))
            .is_some_and(|task| task.list_id == target_id);
        if !remove_list_in_place(&mut self.data, &target_id) {
            return;
        }
        self.navigation_history.remove_list(&target_id);
        if self.settings.startup_list_id.as_deref() == Some(target_id.as_str()) {
            self.settings.startup_list_id = None;
            if self.settings.startup_view == crate::logic::startup::StartupView::List {
                self.settings.startup_view = crate::logic::startup::StartupView::All;
            }
        }
        self.toolbar_menu = None;
        if self.active_list_id.as_deref() == Some(target_id.as_str()) {
            self.active_list_id = None;
            self.active_nav = NavId::MyTasks;
            self.active_tab = TabId::All;
        }
        self.record_navigation();
        self.mark_dirty();
        self.normalize_active_tab();
        if self.selected_task().is_none() || removed_selected {
            self.selected_task_id = self.first_view_candidate_id();
        }
    }
}
