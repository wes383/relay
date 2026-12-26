use super::*;
use crate::app::RelayApp;

impl RelayApp {
    pub(in crate::app) fn sync_animations(
        &mut self,
        now: std::time::Instant,
        previous_task: Option<&str>,
        was_sheet_open: bool,
    ) {
        let mobile_open = self.mobile_nav_open();
        let task_open = self.task_sheet_open();
        let sidebar_open = !self.layout.sidebar_collapsed;
        let inspector_open = crate::logic::layout::inspector_docked(self.tier())
            && (self.selected_task_id.is_some() || self.calendar_day.is_some())
            && !self.inspector_closing;
        let context_menu_expired = self
            .animations
            .sync_context_menu_deadline(self.context_menu.as_ref().is_some_and(|m| m.closing), now);
        let finished = self.animations.sync(
            AnimationInputs {
                mobile_open,
                task_open,
                lists_collapsed: self.lists_collapsed,
                sidebar_open,
                inspector_open,
                selected_task: self.selected_task_id.as_deref(),
                previous_task,
                calendar_day: self.calendar_day.as_deref(),
                was_sheet_open,
                overlays: [
                    (OverlayKind::ListDialog, self.list_dialog.is_some()),
                    (
                        OverlayKind::DeleteListDialog,
                        self.pending_delete_list.is_some(),
                    ),
                    (OverlayKind::TaskDialog, self.task_dialog.is_some()),
                    (
                        OverlayKind::DeleteTaskDialog,
                        self.pending_delete_task.is_some(),
                    ),
                    (OverlayKind::CommandPalette, self.command_palette.is_some()),
                    (OverlayKind::QuickAdd, self.quick_add.is_some()),
                    (
                        OverlayKind::ImportDialog,
                        self.transfer.pending_import.is_some(),
                    ),
                    (OverlayKind::BatchDeleteDialog, self.batch.pending_delete),
                ],
            },
            now,
        );
        for kind in finished {
            self.finish_overlay_close(kind);
        }
        if context_menu_expired {
            self.context_menu = None;
        }
        if !self.task_sheet_open
            && self.calendar_day.is_some()
            && !crate::logic::layout::inspector_docked(self.tier())
            && !self.animations.task_sheet_animating()
            && self.animations.task_sheet_progress() <= 0.0
        {
            self.calendar_day = None;
        }
        if self.inspector_closing
            && !self.animations.inspector_panel_animating()
            && self.animations.inspector_panel_progress() <= 0.0
        {
            self.finish_inspector_close();
        }
    }

    pub(in crate::app) fn finish_overlay_close(&mut self, kind: OverlayKind) {
        match kind {
            OverlayKind::ListDialog => self.list_dialog = None,
            OverlayKind::TaskDialog => self.task_dialog = None,
            OverlayKind::CommandPalette => self.command_palette = None,
            OverlayKind::QuickAdd => self.quick_add = None,
            OverlayKind::DeleteListDialog => {
                let confirmed = self.pending_confirm_delete_list;
                self.pending_confirm_delete_list = false;
                if confirmed {
                    self.perform_delete_list();
                } else {
                    self.pending_delete_list = None;
                }
            }
            OverlayKind::DeleteTaskDialog => {
                let confirmed = self.pending_confirm_delete_task;
                self.pending_confirm_delete_task = false;
                if confirmed {
                    self.perform_delete_task();
                } else {
                    self.pending_delete_task = None;
                }
            }
            OverlayKind::ImportDialog => self.finish_import_close(),
            OverlayKind::BatchDeleteDialog => self.finish_batch_delete_close(),
        }
    }
}
