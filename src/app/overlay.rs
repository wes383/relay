//! Unified Escape dismissal driven by the single overlay z-order table.

use iced::Task;

use super::{InspectorPopover, Message, RelayApp};
use crate::logic::overlay::OverlayLayer;

impl RelayApp {
    pub(super) fn handle_escape(&mut self) -> Task<Message> {
        // Boot and recovery screens replace the whole workspace shell; they are
        // outside the workspace overlay stack.
        if let Some(recovery) = self.recovery.as_mut() {
            recovery.confirm_fresh = false;
            return Task::none();
        }
        if !self.bootstrapped {
            return Task::none();
        }
        for layer in OverlayLayer::escape_order() {
            // Quick-add close returns a task so a tray-triggered capture can
            // hide the window again once dismissed with Esc.
            if layer == OverlayLayer::QuickAdd && self.quick_add.is_some() {
                return self.close_quick_add();
            }
            if self.dismiss_overlay_layer(layer) {
                return Task::none();
            }
        }
        if self.batch.menu.is_some() {
            self.batch_close_menu();
            return Task::none();
        }
        if !self.batch.selected.is_empty() {
            self.clear_batch_selection();
            return Task::none();
        }
        // No popup consumed Escape: leave the sidebar keyboard focus ring.
        self.sidebar_focus = None;
        self.menu_nav = Default::default();
        Task::none()
    }

    pub(super) fn handle_escape_key(&mut self, widget_handled: bool) -> Task<Message> {
        self.keyboard_modality = true;
        if self.ime_state.blocks_escape(self.now_millis()) {
            // IME is composing (or just cancelled composition); Esc belongs to IME.
            return Task::none();
        }
        // When a widget (e.g. a focused text input) already captured Esc to blur
        // itself, only an active drag still intercepts the same press.
        if widget_handled && !self.any_drag_session_active() {
            return Task::none();
        }
        self.handle_escape()
    }

    pub(super) fn handle_ime_event(&mut self, event: &iced::advanced::input_method::Event) {
        use iced::advanced::input_method::Event as ImeEvent;
        let signal = match event {
            ImeEvent::Opened => crate::logic::ime::ImeSignal::Opened,
            ImeEvent::Preedit(content, _) if content.is_empty() => {
                crate::logic::ime::ImeSignal::PreeditClear
            }
            ImeEvent::Preedit(_, _) => crate::logic::ime::ImeSignal::PreeditStart,
            ImeEvent::Commit(_) => crate::logic::ime::ImeSignal::Commit,
            ImeEvent::Closed => crate::logic::ime::ImeSignal::Closed,
        };
        self.ime_state.handle_signal(signal, self.now_millis());
    }

    fn dismiss_overlay_layer(&mut self, layer: OverlayLayer) -> bool {
        match layer {
            OverlayLayer::Base
            | OverlayLayer::ResizeHandles
            | OverlayLayer::BoardDragPreview
            | OverlayLayer::CalendarDragPreview
            | OverlayLayer::Toast => false,
            OverlayLayer::CloseFailedDialog => {
                if self.close_flush_failed.is_some() {
                    self.cancel_close_save();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::ActiveDrag => self.cancel_active_drag(),
            OverlayLayer::QuickAdd => false,
            OverlayLayer::ImportDialog => {
                if self.transfer.pending_import.is_some() {
                    self.cancel_import();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::BatchDeleteDialog => {
                if self.batch.pending_delete {
                    self.batch_cancel_delete();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::CommandPalette => {
                if self.command_palette.is_some() {
                    self.close_command_palette();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::DeleteTaskDialog => {
                if self.pending_delete_task.is_some() {
                    self.cancel_delete_task();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::TaskFormDialog => {
                if self
                    .task_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.open_dropdown.is_some())
                {
                    self.close_task_dialog_dropdown();
                    true
                } else if self.task_dialog.is_some() {
                    self.close_task_dialog();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::DeleteListDialog => {
                if self.pending_delete_list.is_some() {
                    self.cancel_delete_list();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::ListFormDialog => {
                if self.list_dialog.is_some() {
                    self.close_list_dialog();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::ContextMenu => {
                if let Some(menu) = self.context_menu.as_ref() {
                    if menu.open_submenu.is_some() {
                        self.set_context_submenu(None);
                    } else {
                        self.close_context_menu();
                    }
                    true
                } else {
                    false
                }
            }
            OverlayLayer::MobileNav => {
                if self.mobile_nav_open() {
                    self.close_mobile_nav();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::InspectorMenu => {
                if self.inspector.menu_open {
                    self.close_inspector_menu();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::InspectorPicker => {
                if self.inspector.popover == Some(InspectorPopover::Due)
                    && self.inspector.due_time_picker_open
                {
                    self.inspector.due_time_picker_open = false;
                    true
                } else if self.inspector.popover == Some(InspectorPopover::CompletedAt)
                    && self.inspector.completed_time_picker_open
                {
                    self.inspector.completed_time_picker_open = false;
                    true
                } else if self.inspector.popover == Some(InspectorPopover::Repeat)
                    && self.inspector.recurrence_end_picker_open
                {
                    self.inspector.recurrence_end_picker_open = false;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::InspectorPopover => {
                if self.inspector.popover.is_some() {
                    self.inspector.popover = None;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::InspectorDraft => {
                if self.inspector.title_draft.is_some() {
                    self.inspector.title_draft = None;
                    true
                } else if self.inspector.description_draft.is_some() {
                    self.inspector.description_draft = None;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::SubtaskAdding => {
                if self.inspector.subtask_adding {
                    self.cancel_subtask_add();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::TaskSheet => {
                if self.task_sheet_open() {
                    if self.selected_task().is_none() && self.calendar_day.is_some() {
                        self.close_calendar_day_panel();
                    } else {
                        self.close_inspector();
                    }
                    true
                } else {
                    false
                }
            }
            OverlayLayer::CalendarDayPanel => {
                if self.calendar_day.is_some() && !self.inspector_open() {
                    self.calendar_day = None;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::CalendarUnscheduled => {
                if self.calendar_unscheduled_open {
                    self.calendar_unscheduled_open = false;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::SettingsMenu => {
                if self.settings_menu.is_some() {
                    self.close_settings_menu();
                    true
                } else {
                    false
                }
            }
            OverlayLayer::ToolbarMenu => {
                if self.toolbar_menu.is_some() {
                    self.toolbar_menu = None;
                    true
                } else {
                    false
                }
            }
            OverlayLayer::ListMenu => {
                if self.list_menu_open.is_some() {
                    self.close_list_menu();
                    true
                } else {
                    false
                }
            }
        }
    }
}
