//! Task dialog entry points and default seeding from the active workspace view.

use iced::Task;
use iced::widget::operation;

use super::{RelayApp, TaskDialogSeed, TaskDialogState, task_dialog_title_id};
use crate::app::animation::OverlayKind;
use crate::app::{InspectorState, Message};
use crate::logic::date_key::add_days;
use crate::logic::workspace_data::{NavId, TabId, TaskPriority};

impl RelayApp {
    pub(in crate::app) fn other_modal_open(&self) -> bool {
        let open = |kind, present| present && !self.animations.overlay_closing(kind);
        open(OverlayKind::ListDialog, self.list_dialog.is_some())
            || open(
                OverlayKind::DeleteListDialog,
                self.pending_delete_list.is_some(),
            )
            || open(OverlayKind::TaskDialog, self.task_dialog.is_some())
            || open(
                OverlayKind::DeleteTaskDialog,
                self.pending_delete_task.is_some(),
            )
            || open(OverlayKind::CommandPalette, self.command_palette.is_some())
            || open(OverlayKind::QuickAdd, self.quick_add.is_some())
            || open(
                OverlayKind::ImportDialog,
                self.transfer.pending_import.is_some(),
            )
            || open(OverlayKind::BatchDeleteDialog, self.batch.pending_delete)
    }

    pub(in crate::app) fn modal_open(&self) -> bool {
        !self.bootstrapped
            || self.recovery.is_some()
            || self.close_flush_failed.is_some()
            || self.other_modal_open()
            || (self.context_menu.is_some() && !self.context_menu_closing())
    }

    pub(in crate::app) fn start_new_task(&mut self) -> Task<Message> {
        if self.modal_open() || self.any_drag_session_active() {
            return Task::none();
        }
        self.settings_menu = None;
        self.settings_open = false;
        let list_id = self.active_list_id.clone();
        let due_date = if list_id.is_none() && self.active_nav == NavId::Today {
            Some(self.today.clone())
        } else {
            None
        };
        self.open_create_task_dialog(TaskDialogSeed::new(
            list_id,
            due_date,
            None,
            TaskPriority::P4,
        ))
    }

    pub(in crate::app) fn start_new_task_for_view(&mut self) -> Task<Message> {
        if self.modal_open() || self.any_drag_session_active() {
            return Task::none();
        }
        let view = self.workspace_view();
        let list_id = view.default_list_for_add.map(str::to_string);
        let mut due_date = None;
        if view.tabs_enabled {
            match view.visible_tab {
                TabId::Today => due_date = Some(self.today.clone()),
                TabId::Upcoming => due_date = Some(add_days(&self.today, 1)),
                TabId::Unscheduled | TabId::All | TabId::Overdue => {}
            }
        } else if view.is_today_view {
            due_date = Some(self.today.clone());
        }
        self.open_create_task_dialog(TaskDialogSeed::new(
            list_id,
            due_date,
            None,
            TaskPriority::P4,
        ))
    }

    pub(in crate::app) fn start_group_new_task(&mut self, group_id: &str) -> Task<Message> {
        if self.modal_open() || self.any_drag_session_active() {
            return Task::none();
        }
        let view = self.workspace_view();
        let Some(group) = view.groups.iter().find(|group| group.id == group_id) else {
            return Task::none();
        };
        let defaults = group.add_defaults.clone().unwrap_or_default();
        let seed = TaskDialogSeed::new(
            defaults
                .list_id
                .or_else(|| view.default_list_for_add.map(str::to_string)),
            defaults.due_date.flatten(),
            None,
            defaults.priority.unwrap_or(TaskPriority::P4),
        );
        self.collapsed_groups.remove(group_id);
        self.animations.set_group_reveal_instant(group_id, true);
        self.open_create_task_dialog(seed)
    }

    pub(in crate::app) fn open_create_task_dialog(
        &mut self,
        seed: TaskDialogSeed,
    ) -> Task<Message> {
        self.commit_inspector_edits();
        self.inspector = InspectorState::default();
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.mobile_nav_open = false;
        let state = TaskDialogState::create(seed, &self.data.lists, &self.today);
        self.animations
            .cancel_overlay_close(OverlayKind::TaskDialog);
        self.task_dialog = Some(state);
        operation::focus(task_dialog_title_id())
    }

    pub(in crate::app) fn start_edit_selected_task(&mut self) -> Task<Message> {
        if self.modal_open() {
            return Task::none();
        }
        let Some(task_id) = self.selected_task_id.clone() else {
            return Task::none();
        };
        self.open_edit_task_dialog(&task_id)
    }
}
