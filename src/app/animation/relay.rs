use super::*;
use crate::app::RelayApp;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;

impl RelayApp {
    pub(in crate::app) fn sync_animations(
        &mut self,
        now: Instant,
        previous_task: Option<&str>,
        was_sheet_open: bool,
    ) {
        let mobile_open = self.mobile_nav_open();
        let task_open = self.task_sheet_open();
        let selected = self.selected_task_id.clone();
        let calendar_day = self.calendar_day.clone();
        let sidebar_open = !self.layout.sidebar_collapsed;
        let inspector_open = crate::logic::layout::inspector_docked(self.tier())
            && (selected.is_some() || calendar_day.is_some())
            && !self.inspector_closing;
        let anchored_signature = self.anchored_overlay_signature();
        self.animations
            .watch_anchored_overlays(anchored_signature, now);
        let finished = self.animations.sync(
            AnimationInputs {
                mobile_open,
                task_open,
                lists_collapsed: self.lists_collapsed,
                sidebar_open,
                inspector_open,
                selected_task: selected.as_deref(),
                previous_task,
                calendar_day: calendar_day.as_deref(),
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
                    (OverlayKind::ContextMenu, self.context_menu.is_some()),
                ],
            },
            now,
        );
        for kind in finished {
            self.finish_overlay_close(kind);
        }
        if self.inspector_closing
            && !self.animations.inspector_panel_animating()
            && self.animations.inspector_panel_progress() <= 0.0
        {
            self.finish_inspector_close();
        }
    }

    pub(in crate::app) fn anchored_overlay_signature(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        let toolbar_tag = match self.toolbar_menu {
            Some(crate::app::ToolbarMenu::Group) => 1_u8,
            Some(crate::app::ToolbarMenu::Sort) => 2,
            None => 0,
        };
        hasher.write_u8(toolbar_tag);
        self.list_menu_open.hash(&mut hasher);
        hasher.write_u8(self.calendar_unscheduled_open as u8);
        let settings_tag = match self.settings_menu {
            Some(crate::app::SettingsMenu::Language) => 1_u8,
            Some(crate::app::SettingsMenu::Theme) => 2,
            Some(crate::app::SettingsMenu::DateFormat) => 3,
            Some(crate::app::SettingsMenu::TimeFormat) => 4,
            Some(crate::app::SettingsMenu::WeekStart) => 5,
            None => 0,
        };
        hasher.write_u8(settings_tag);
        hasher.write_u8(self.inspector.menu_open as u8);
        let popover_tag = match self.inspector.popover {
            Some(crate::app::InspectorPopover::List) => 1_u8,
            Some(crate::app::InspectorPopover::Priority) => 2,
            Some(crate::app::InspectorPopover::Due) => 3,
            Some(crate::app::InspectorPopover::Repeat) => 4,
            Some(crate::app::InspectorPopover::CompletedAt) => 5,
            None => 0,
        };
        hasher.write_u8(popover_tag);
        hasher.write_u8(self.inspector.due_time_picker_open as u8);
        hasher.write_u8(self.inspector.recurrence_end_picker_open as u8);
        hasher.write_u8(self.inspector.completed_time_picker_open as u8);
        let dialog_dropdown = self
            .task_dialog
            .as_ref()
            .and_then(|dialog| dialog.open_dropdown)
            .map_or(0_u8, |dropdown| match dropdown {
                crate::app::TaskDialogDropdown::List => 1,
                crate::app::TaskDialogDropdown::Repeat => 2,
                crate::app::TaskDialogDropdown::DueDate => 3,
                crate::app::TaskDialogDropdown::DueTime => 4,
                crate::app::TaskDialogDropdown::RepeatEndDate => 5,
            });
        hasher.write_u8(dialog_dropdown);
        hasher.finish()
    }

    pub(in crate::app) fn finish_overlay_close(&mut self, kind: OverlayKind) {
        match kind {
            OverlayKind::ListDialog => self.list_dialog = None,
            OverlayKind::TaskDialog => self.task_dialog = None,
            OverlayKind::CommandPalette => self.command_palette = None,
            OverlayKind::ContextMenu => self.context_menu = None,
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
        }
    }
}
