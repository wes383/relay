//! Right-click context menu state, opening rules, and menu actions.

use iced::Point;
use iced::Task;
use iced::widget::operation;

use super::animation::OverlayKind;
use super::inspector::InspectorState;
use super::task_dialog::task_dialog_title_id;
use super::{Message, RelayApp, TaskDialogState};
use crate::logic::context_menu::MenuPlacement;
use crate::logic::task_mutations::{
    set_task_list_in_place, set_task_priority_in_place, set_task_reminder_in_place,
};
use crate::logic::workspace_data::{TaskPriority, ViewMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextSubmenuKind {
    Priority,
    Reminder,
    MoveToList,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextMenuTarget {
    Task(String),
    List(String),
    Batch,
}

#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub target: ContextMenuTarget,
    pub position: Point,
    pub placement: MenuPlacement,
    pub open_submenu: Option<ContextSubmenuKind>,
    pub closing: bool,
}

#[derive(Debug, Clone)]
pub enum ContextMenuAction {
    ToggleTask(String),
    EditTask(String),
    SetPriority(String, TaskPriority),
    SetReminder(String, Option<u32>),
    MoveToList(String, String),
    DeleteTask(String),
    RenameList(String),
    DeleteList(String),
    BatchSetPriority(TaskPriority),
    BatchSetReminder(Option<u32>),
    BatchMoveToList(String),
}

impl RelayApp {
    fn context_menu_blocked(&self) -> bool {
        self.other_modal_open()
            || self.resize_drag.is_some()
            || self.board_drag.is_some()
            || self.calendar_drag.is_some()
            || self.list_drag.is_some()
    }

    fn close_competing_popups(&mut self) {
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.calendar_unscheduled_open = false;
        self.inspector.menu_open = false;
        self.inspector.popover = None;
    }

    pub(super) fn open_task_context_menu(&mut self, task_id: String, position: Point) {
        if self.context_menu_blocked() || !self.data.tasks.iter().any(|task| task.id == task_id) {
            return;
        }
        self.commit_inspector_edits();
        self.close_competing_popups();
        self.animations.cancel_context_menu_close();
        self.menu_nav = Default::default();
        self.context_menu = Some(ContextMenuState {
            target: ContextMenuTarget::Task(task_id),
            position,
            placement: MenuPlacement::Pointer,
            open_submenu: None,
            closing: false,
        });
    }

    pub(super) fn open_list_context_menu(&mut self, list_id: String, position: Point) {
        if self.context_menu_blocked() || !self.data.lists.iter().any(|list| list.id == list_id) {
            return;
        }
        self.commit_inspector_edits();
        self.close_competing_popups();
        self.animations.cancel_context_menu_close();
        self.menu_nav = Default::default();
        self.context_menu = Some(ContextMenuState {
            target: ContextMenuTarget::List(list_id),
            position,
            placement: MenuPlacement::Pointer,
            open_submenu: None,
            closing: false,
        });
    }

    pub(super) fn open_batch_context_menu(&mut self, position: Point) {
        if self.context_menu_blocked()
            || self.batch.selected.is_empty()
            || self.settings_open
            || self.view_mode != ViewMode::List
        {
            return;
        }
        self.commit_inspector_edits();
        self.close_competing_popups();
        self.animations.cancel_context_menu_close();
        self.menu_nav = Default::default();
        self.context_menu = Some(ContextMenuState {
            target: ContextMenuTarget::Batch,
            position,
            placement: MenuPlacement::AboveRight,
            open_submenu: None,
            closing: false,
        });
    }

    pub(super) fn close_context_menu(&mut self) {
        if let Some(menu) = self.context_menu.as_mut()
            && !menu.closing
        {
            menu.closing = true;
            let now = self.boot_config.clock.now_instant();
            self.animations.start_context_menu_close(now);
        }
    }

    pub(crate) fn context_menu_closing(&self) -> bool {
        self.context_menu.as_ref().is_some_and(|menu| menu.closing)
    }

    pub(super) fn set_context_submenu(&mut self, submenu: Option<ContextSubmenuKind>) {
        let Some(menu) = self.context_menu.as_mut() else {
            return;
        };
        if !matches!(
            menu.target,
            ContextMenuTarget::Task(_) | ContextMenuTarget::Batch
        ) {
            return;
        }
        if menu.open_submenu != submenu {
            menu.open_submenu = submenu;
            self.menu_nav.context_submenu_index = None;
        }
    }

    pub(super) fn open_edit_task_dialog(&mut self, task_id: &str) -> Task<Message> {
        if self.modal_open() {
            return Task::none();
        }
        let Some(task) = self
            .data
            .tasks
            .iter()
            .find(|task| task.id == task_id)
            .cloned()
        else {
            return Task::none();
        };
        self.commit_inspector_edits();
        self.inspector = InspectorState::default();
        self.animations
            .cancel_overlay_close(OverlayKind::TaskDialog);
        self.task_dialog = Some(TaskDialogState::edit(&task, &self.today));
        operation::focus(task_dialog_title_id())
    }

    fn apply_task_priority(&mut self, task_id: &str, priority: TaskPriority) {
        if set_task_priority_in_place(&mut self.data, task_id, priority) {
            self.mark_dirty();
        }
    }

    fn apply_task_reminder(&mut self, task_id: &str, lead_minutes: Option<u32>) {
        if set_task_reminder_in_place(&mut self.data, task_id, lead_minutes) {
            self.mark_dirty();
        }
    }

    fn apply_task_list(&mut self, task_id: &str, list_id: &str) {
        if !self.data.lists.iter().any(|list| list.id == list_id) {
            return;
        }
        if set_task_list_in_place(&mut self.data, task_id, list_id) {
            self.mark_dirty();
        }
    }

    pub(super) fn handle_context_menu_action(
        &mut self,
        action: ContextMenuAction,
    ) -> Task<Message> {
        if self.context_menu.is_none() {
            return Task::none();
        }
        let opens_other_modal = matches!(
            &action,
            ContextMenuAction::EditTask(_) | ContextMenuAction::RenameList(_)
        );
        if opens_other_modal {
            self.context_menu = None;
            self.animations.cancel_context_menu_close();
        } else {
            self.close_context_menu();
        }
        match action {
            ContextMenuAction::ToggleTask(task_id) => {
                self.toggle_task(&task_id);
                Task::none()
            }
            ContextMenuAction::EditTask(task_id) => self.open_edit_task_dialog(&task_id),
            ContextMenuAction::SetPriority(task_id, priority) => {
                self.apply_task_priority(&task_id, priority);
                Task::none()
            }
            ContextMenuAction::SetReminder(task_id, lead_minutes) => {
                self.apply_task_reminder(&task_id, lead_minutes);
                Task::none()
            }
            ContextMenuAction::MoveToList(task_id, list_id) => {
                self.apply_task_list(&task_id, &list_id);
                Task::none()
            }
            ContextMenuAction::DeleteTask(task_id) => {
                self.request_delete_task(task_id);
                Task::none()
            }
            ContextMenuAction::RenameList(list_id) => self.start_edit_list(&list_id),
            ContextMenuAction::DeleteList(list_id) => {
                self.request_delete_list(&list_id);
                Task::none()
            }
            ContextMenuAction::BatchSetPriority(priority) => {
                self.batch_set_priority(priority);
                Task::none()
            }
            ContextMenuAction::BatchSetReminder(lead_minutes) => {
                self.batch_set_reminder(lead_minutes);
                Task::none()
            }
            ContextMenuAction::BatchMoveToList(list_id) => {
                self.batch_move_to_list(&list_id);
                Task::none()
            }
        }
    }
}
