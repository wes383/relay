//! Inspector inline editing: title, description, and subtasks.

use iced::Task;
use iced::widget::{Id, operation, text_editor};

use super::description_edit::apply_description_action;
use super::{Message, RelayApp};
use crate::logic::date_key::format_date_key;
use crate::logic::date_picker::month_or_today;
use crate::logic::task_mutations::{
    add_subtask_in_place, delete_subtask_in_place, set_task_description_in_place,
    set_task_title_in_place, toggle_subtask_in_place,
};
use crate::logic::workspace_data::{Subtask, new_id};

pub use super::inspector_state::{InspectorPopover, InspectorState, RecurrenceDraft};

pub const INSPECTOR_TITLE_INPUT_ID: &str = "inspector-title-input";
pub const INSPECTOR_DESCRIPTION_ID: &str = "inspector-description-editor";
pub const INSPECTOR_SUBTASK_INPUT_ID: &str = "inspector-subtask-input";

pub fn inspector_title_input_id() -> Id {
    Id::new(INSPECTOR_TITLE_INPUT_ID)
}

pub fn inspector_description_id() -> Id {
    Id::new(INSPECTOR_DESCRIPTION_ID)
}

pub fn inspector_subtask_input_id() -> Id {
    Id::new(INSPECTOR_SUBTASK_INPUT_ID)
}

impl RelayApp {
    pub(super) fn close_inspector(&mut self) {
        if crate::logic::layout::inspector_docked(self.tier()) {
            self.begin_inspector_close();
            return;
        }
        self.commit_inspector_edits();
        self.inspector = InspectorState::default();
        self.task_sheet_open = false;
        self.selected_task_id = None;
    }

    /// Starts the docked inspector exit transition; selection is kept until
    /// the width reveal finishes so the panel stays painted while sliding out.
    pub(super) fn begin_inspector_close(&mut self) {
        if self.inspector_closing {
            return;
        }
        self.commit_inspector_edits();
        self.inspector = InspectorState::default();
        self.task_sheet_open = false;
        self.inspector_closing = true;
        self.cancel_inspector_resize();
        self.mark_dirty();
    }

    pub(super) fn finish_inspector_close(&mut self) {
        self.inspector_closing = false;
        self.calendar_day = None;
        self.selected_task_id = None;
        self.inspector = InspectorState::default();
        self.task_sheet_open = false;
    }

    fn cancel_inspector_resize(&mut self) {
        if self
            .resize_drag
            .is_some_and(|drag| drag.target == crate::logic::layout::ResizeTarget::Inspector)
        {
            self.cancel_resize();
        }
    }

    pub(super) fn prepare_task_switch(&mut self) {
        self.commit_inspector_edits();
        self.inspector = InspectorState::default();
    }

    pub(super) fn commit_inspector_edits(&mut self) {
        self.commit_title_edit();
        self.commit_description_edit();
    }

    pub(super) fn start_title_edit(&mut self) -> Task<Message> {
        self.commit_description_edit();
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        let Some(title) = self.selected_task().map(|task| task.title.clone()) else {
            return Task::none();
        };
        self.inspector.title_draft = Some(title);
        operation::focus(inspector_title_input_id())
    }

    pub(super) fn submit_title_edit(&mut self) {
        self.commit_title_edit();
    }

    pub(super) fn collect_title_edit(&mut self) -> bool {
        let Some(draft) = self.inspector.title_draft.take() else {
            return false;
        };
        let trimmed = draft.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Some(task_id) = self.selected_task_id.clone() else {
            return false;
        };
        let unchanged = self
            .selected_task()
            .is_some_and(|task| task.title == trimmed);
        if unchanged {
            return false;
        }
        if !set_task_title_in_place(&mut self.data, &task_id, trimmed) {
            return false;
        }
        self.mark_dirty();
        true
    }

    fn commit_title_edit(&mut self) {
        self.collect_title_edit();
    }

    pub(super) fn start_description_edit(&mut self) -> Task<Message> {
        self.commit_title_edit();
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        let Some(description) = self.selected_task().map(|task| task.description.clone()) else {
            return Task::none();
        };
        self.inspector.description_draft = Some(text_editor::Content::with_text(&description));
        operation::focus(inspector_description_id())
    }

    pub(super) fn on_description_action(&mut self, action: text_editor::Action) {
        let Some(content) = self.inspector.description_draft.as_mut() else {
            return;
        };
        apply_description_action(content, action);
    }

    pub(super) fn commit_description_edit(&mut self) {
        let Some(content) = self.inspector.description_draft.take() else {
            return;
        };
        let text = content.text();
        let trimmed = text.trim();
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        let unchanged = self
            .selected_task()
            .is_some_and(|task| task.description == trimmed);
        if unchanged {
            return;
        }
        if set_task_description_in_place(&mut self.data, &task_id, trimmed) {
            self.mark_dirty();
        }
    }

    pub(super) fn start_subtask_add(&mut self) -> Task<Message> {
        self.commit_inspector_edits();
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        self.inspector.subtask_adding = true;
        self.inspector.subtask_title.clear();
        operation::focus(inspector_subtask_input_id())
    }

    pub(super) fn submit_subtask_add(&mut self) -> Task<Message> {
        let title = self.inspector.subtask_title.trim().to_string();
        if title.is_empty() {
            return Task::none();
        }
        let Some(task_id) = self.selected_task_id.clone() else {
            return Task::none();
        };
        let subtask = Subtask {
            id: new_id("sub"),
            title,
            done: false,
        };
        if add_subtask_in_place(&mut self.data, &task_id, subtask) {
            self.inspector.subtask_title.clear();
            self.mark_dirty();
        }
        operation::focus(inspector_subtask_input_id())
    }

    pub(super) fn cancel_subtask_add(&mut self) {
        self.inspector.subtask_adding = false;
        self.inspector.subtask_title.clear();
    }

    pub(super) fn toggle_subtask(&mut self, subtask_id: &str) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        if toggle_subtask_in_place(&mut self.data, &task_id, subtask_id) {
            self.mark_dirty();
        }
    }

    pub(super) fn delete_subtask(&mut self, subtask_id: &str) {
        let Some(task_id) = self.selected_task_id.clone() else {
            return;
        };
        if delete_subtask_in_place(&mut self.data, &task_id, subtask_id) {
            self.mark_dirty();
        }
    }

    pub(super) fn toggle_inspector_due_time_picker(&mut self) -> bool {
        let open = !self.inspector.due_time_picker_open;
        self.inspector.due_time_picker_open = open;
        open
    }

    pub(super) fn toggle_inspector_completed_time_picker(&mut self) -> bool {
        let open = !self.inspector.completed_time_picker_open;
        self.inspector.completed_time_picker_open = open;
        open
    }

    pub(super) fn open_inspector_popover(&mut self, popover: InspectorPopover) {
        self.commit_inspector_edits();
        self.inspector.menu_open = false;
        self.inspector.recurrence_end_picker_open = false;
        self.inspector.due_time_picker_open = false;
        self.inspector.completed_time_picker_open = false;
        if self.inspector.popover == Some(popover) {
            self.inspector.popover = None;
            return;
        }
        let Some(task) = self.selected_task().cloned() else {
            return;
        };
        self.inspector.popover = Some(popover);
        match popover {
            InspectorPopover::Due => {
                let due_date = task.due_date.unwrap_or_default();
                self.inspector.due_month = month_or_today(&due_date, &self.today);
                self.inspector.due_date_input = due_date;
                self.inspector.due_time_input = task.due_time.unwrap_or_default();
            }
            InspectorPopover::Reminder => {
                let custom_lead = task
                    .reminder_lead_minutes
                    .filter(|lead| !crate::logic::reminder::REMINDER_PRESETS.contains(lead));
                self.inspector.reminder_custom_input =
                    custom_lead.map(|lead| lead.to_string()).unwrap_or_default();
            }
            InspectorPopover::Repeat => {
                let draft = RecurrenceDraft::new(
                    task.recurrence.as_ref(),
                    task.due_date.as_deref(),
                    &self.today,
                );
                self.inspector.recurrence_end_month = month_or_today(&draft.end_date, &self.today);
                self.inspector.recurrence = Some(draft);
            }
            InspectorPopover::CompletedAt => {
                let timestamp = task.completed_at.unwrap_or_else(|| self.now_millis());
                let datetime = crate::logic::date_key::local_datetime_from_millis(timestamp);
                let date = format_date_key(datetime.date());
                self.inspector.completed_month = month_or_today(&date, &self.today);
                self.inspector.completed_date_input = date;
                self.inspector.completed_time_input = datetime.time().format("%H:%M").to_string();
            }
            InspectorPopover::List | InspectorPopover::Priority => {}
        }
    }
}
