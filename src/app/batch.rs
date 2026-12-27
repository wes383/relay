//! Batch task selection (Ctrl/Shift click) and bulk actions in the list view.

use std::collections::BTreeSet;

use iced::keyboard::Modifiers;

use super::animation::OverlayKind;
use super::inspector::InspectorState;
use super::{ContextMenuTarget, RelayApp};
use crate::logic::batch::{
    batch_delete, batch_move_to_list, batch_set_done, batch_set_priority, batch_set_reminder,
    range_selected, toggle_selected, visible_task_ids,
};
use crate::logic::workspace_data::{TaskPriority, ViewMode};
use crate::strings::messages;

#[derive(Default)]
pub(crate) struct BatchState {
    pub(super) selected: BTreeSet<String>,
    pub(super) anchor: Option<String>,
    pub pending_delete: bool,
    pub delete_confirmed: bool,
}

impl RelayApp {
    pub fn batch_selected_count(&self) -> usize {
        self.batch.selected.len()
    }

    pub fn is_batch_selected(&self, task_id: &str) -> bool {
        self.batch.selected.contains(task_id)
    }

    pub fn batch_all_done(&self) -> bool {
        !self.batch.selected.is_empty()
            && self.batch.selected.iter().all(|id| {
                self.data
                    .tasks
                    .iter()
                    .find(|task| &task.id == id)
                    .is_some_and(|task| task.done)
            })
    }

    pub(crate) fn pending_batch_delete(&self) -> bool {
        self.batch.pending_delete
    }

    pub(super) fn close_batch_context_menu(&mut self) {
        if self
            .context_menu
            .as_ref()
            .is_some_and(|menu| menu.target == ContextMenuTarget::Batch)
        {
            self.context_menu = None;
            self.animations.cancel_context_menu_close();
        }
    }

    pub(super) fn clear_batch_selection(&mut self) {
        self.batch.selected.clear();
        self.batch.anchor = None;
        self.close_batch_context_menu();
    }

    pub(super) fn batch_toggle_task(&mut self, task_id: &str) {
        toggle_selected(&mut self.batch.selected, task_id);
        self.batch.anchor = Some(task_id.to_owned());
        self.close_batch_context_menu();
    }

    pub(super) fn batch_select_range(&mut self, task_id: &str) {
        let Some(anchor) = self.batch.anchor.clone() else {
            return;
        };
        let view = self.workspace_view();
        let visible = visible_task_ids(&view);
        if let Some(ids) = range_selected(&visible, &anchor, task_id) {
            self.batch.selected.extend(ids);
        }
    }

    pub(super) fn batch_select_all(&mut self) {
        if self.settings_open() || self.view_mode() != ViewMode::List {
            return;
        }
        let view = self.workspace_view();
        let ids = visible_task_ids(&view);
        self.batch.anchor = ids.first().cloned();
        self.batch.selected = ids.into_iter().collect();
        self.close_batch_context_menu();
    }

    pub(super) fn prune_batch_selection(&mut self) {
        if self.batch.selected.is_empty() {
            return;
        }
        let tasks = &self.data.tasks;
        self.batch
            .selected
            .retain(|id| tasks.iter().any(|task| &task.id == id));
        if self
            .batch
            .anchor
            .as_ref()
            .is_some_and(|anchor| !tasks.iter().any(|task| &task.id == anchor))
        {
            self.batch.anchor = None;
        }
        if self.batch.selected.is_empty() {
            self.batch.anchor = None;
            self.close_batch_context_menu();
        }
    }

    pub(super) fn batch_mark_done(&mut self, done: bool) {
        let ids: Vec<String> = self.batch.selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let now = self.now_millis();
        let snapshot = self.data.clone();
        let changed = batch_set_done(&mut self.data, &ids, done, now);
        if changed == 0 {
            return;
        }
        self.mark_dirty();
        self.clear_batch_selection();
        let m = messages(self.settings.locale);
        let title = if done {
            (m.toast.batch_completed)(changed)
        } else {
            (m.toast.batch_reopened)(changed)
        };
        self.push_snapshot_undo_toast(title, snapshot);
    }

    pub(super) fn batch_set_priority(&mut self, priority: TaskPriority) {
        let ids: Vec<String> = self.batch.selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let snapshot = self.data.clone();
        let changed = batch_set_priority(&mut self.data, &ids, priority);
        if changed == 0 {
            return;
        }
        self.mark_dirty();
        self.clear_batch_selection();
        let title = (messages(self.settings.locale).toast.batch_priority)(changed);
        self.push_snapshot_undo_toast(title, snapshot);
    }

    pub(super) fn batch_move_to_list(&mut self, list_id: &str) {
        let ids: Vec<String> = self.batch.selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let snapshot = self.data.clone();
        let changed = batch_move_to_list(&mut self.data, &ids, list_id);
        if changed == 0 {
            return;
        }
        self.mark_dirty();
        self.clear_batch_selection();
        let title = (messages(self.settings.locale).toast.batch_moved)(changed);
        self.push_snapshot_undo_toast(title, snapshot);
    }

    pub(super) fn batch_set_reminder(&mut self, lead_minutes: Option<u32>) {
        let ids: Vec<String> = self.batch.selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let snapshot = self.data.clone();
        let changed = batch_set_reminder(&mut self.data, &ids, lead_minutes);
        if changed == 0 {
            return;
        }
        self.mark_dirty();
        self.clear_batch_selection();
        let title = (messages(self.settings.locale).toast.batch_reminder)(changed);
        self.push_snapshot_undo_toast(title, snapshot);
    }

    pub(super) fn batch_request_delete(&mut self) {
        if self.batch.selected.is_empty() {
            return;
        }
        self.commit_inspector_edits();
        self.close_batch_context_menu();
        self.batch.delete_confirmed = false;
        self.batch.pending_delete = true;
        self.animations
            .cancel_overlay_close(OverlayKind::BatchDeleteDialog);
    }

    pub(super) fn batch_cancel_delete(&mut self) {
        if self.batch.pending_delete
            && !self
                .animations
                .overlay_closing(OverlayKind::BatchDeleteDialog)
        {
            self.batch.delete_confirmed = false;
            self.animations
                .close_overlay(OverlayKind::BatchDeleteDialog);
        }
    }

    pub(super) fn batch_confirm_delete(&mut self) {
        if self.batch.pending_delete
            && !self
                .animations
                .overlay_closing(OverlayKind::BatchDeleteDialog)
        {
            self.batch.delete_confirmed = true;
            self.animations
                .close_overlay(OverlayKind::BatchDeleteDialog);
        }
    }

    pub(super) fn finish_batch_delete_close(&mut self) {
        let confirmed = std::mem::take(&mut self.batch.delete_confirmed);
        self.batch.pending_delete = false;
        if !confirmed {
            return;
        }
        let ids: Vec<String> = self.batch.selected.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let selected_removed = self
            .selected_task_id
            .as_deref()
            .is_some_and(|selected| ids.iter().any(|id| id == selected));
        let snapshot = self.data.clone();
        let deleted = batch_delete(&mut self.data, &ids);
        if deleted == 0 {
            return;
        }
        self.mark_dirty();
        self.clear_batch_selection();
        if selected_removed {
            let view = self.workspace_view();
            self.selected_task_id = if view.flat_mode {
                view.flat_tasks.first().map(|task| task.id.clone())
            } else {
                view.groups
                    .iter()
                    .flat_map(|group| group.tasks.iter())
                    .next()
                    .map(|task| task.id.clone())
            };
            self.inspector = InspectorState::default();
        }
        let title = (messages(self.settings.locale).toast.batch_deleted)(deleted);
        self.push_snapshot_undo_toast(title, snapshot);
    }

    pub(super) fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.keyboard_modifiers = modifiers;
    }
}
