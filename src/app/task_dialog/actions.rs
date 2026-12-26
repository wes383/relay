use crate::app::animation::OverlayKind;
use crate::app::{InspectorState, RelayApp};
use crate::logic::task_mutations::delete_task_in_place;
use crate::logic::workspace_data::TaskPriority;

impl RelayApp {
    pub(in crate::app) fn set_task_dialog_due_time(&mut self, value: String) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.due_time = value;
            dialog.error = None;
            if dialog.due_time.trim().is_empty() {
                dialog.clear_reminder();
            }
        }
    }

    pub(in crate::app) fn select_task_dialog_priority(&mut self, priority: TaskPriority) {
        if let Some(dialog) = self.task_dialog.as_mut() {
            dialog.priority = priority;
            dialog.error = None;
        }
    }

    pub(in crate::app) fn toggle_inspector_menu(&mut self) {
        self.inspector.menu_open = !self.inspector.menu_open;
    }

    pub(in crate::app) fn close_inspector_menu(&mut self) {
        self.inspector.menu_open = false;
    }

    pub(in crate::app) fn request_delete_selected_task(&mut self) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        self.request_delete_task(task_id);
    }

    pub(in crate::app) fn request_delete_task(&mut self, task_id: String) {
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        self.commit_inspector_edits();
        if self.data.tasks.iter().any(|task| task.id == task_id) {
            self.animations
                .cancel_overlay_close(OverlayKind::DeleteTaskDialog);
            self.pending_confirm_delete_task = false;
            self.pending_delete_task = Some(task_id);
        }
    }

    pub(in crate::app) fn cancel_delete_task(&mut self) {
        if self
            .animations
            .overlay_closing(OverlayKind::DeleteTaskDialog)
            || self.pending_delete_task.is_none()
        {
            return;
        }
        self.animations.close_overlay(OverlayKind::DeleteTaskDialog);
    }

    pub(in crate::app) fn confirm_delete_task(&mut self) {
        if self
            .animations
            .overlay_closing(OverlayKind::DeleteTaskDialog)
            || self.pending_delete_task.is_none()
        {
            return;
        }
        self.pending_confirm_delete_task = true;
        self.animations.close_overlay(OverlayKind::DeleteTaskDialog);
    }

    pub(in crate::app) fn perform_delete_task(&mut self) {
        let Some(target_id) = self.pending_delete_task.take() else {
            return;
        };
        let was_selected = self.selected_task_id.as_deref() == Some(target_id.as_str());
        if !delete_task_in_place(&mut self.data, &target_id) {
            return;
        }
        self.mark_dirty();
        if was_selected {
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
    }
}
