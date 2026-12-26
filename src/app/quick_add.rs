//! Todoist-style quick-add overlay state and actions.

use iced::Task;
use iced::widget::{Id, operation};

use super::animation::OverlayKind;
use super::task_dialog::TaskDialogSeed;
use super::{Message, RelayApp};
use crate::logic::nlp_input::{ParseContext, ParsedTaskInput, parse_task_input};
use crate::logic::quick_add::{build_quick_add_draft, default_quick_add_list_id};
use crate::logic::task_mutations::create_task_in_place;
use crate::logic::workspace_data::new_id;

pub const QUICK_ADD_INPUT_ID: &str = "quick-add-input";

pub fn quick_add_input_id() -> Id {
    Id::new(QUICK_ADD_INPUT_ID)
}

#[derive(Debug, Clone)]
pub struct QuickAddState {
    pub input: String,
    pub parsed: ParsedTaskInput,
    default_list_id: String,
}

impl QuickAddState {
    pub(super) fn new(input: String, parsed: ParsedTaskInput, default_list_id: String) -> Self {
        Self {
            input,
            parsed,
            default_list_id,
        }
    }

    pub(super) fn default_list_id(&self) -> &str {
        &self.default_list_id
    }

    /// Explicit `#list` wins; otherwise the default list captured on open.
    pub fn resolved_list_id(&self) -> Option<&str> {
        self.parsed
            .list_id
            .as_deref()
            .or_else(|| (!self.default_list_id.is_empty()).then_some(self.default_list_id.as_str()))
    }
}

#[cfg(test)]
mod tests;

impl RelayApp {
    pub(super) fn parse_quick_add_input(&self, input: &str) -> ParsedTaskInput {
        parse_task_input(
            input,
            &ParseContext {
                today: &self.today,
                now_minutes: self.minutes_now().clamp(0, 1439) as u32,
                week_start: self.settings.week_start,
                lists: &self.data.lists,
            },
        )
    }

    pub(super) fn open_quick_add(&mut self) -> Task<Message> {
        self.close_context_menu();
        if self.modal_open() || self.any_drag_session_active() {
            return Task::none();
        }
        self.commit_inspector_edits();
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.settings_menu = None;
        self.mobile_nav_open = false;
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        self.animations.cancel_overlay_close(OverlayKind::QuickAdd);
        let parsed = self.parse_quick_add_input("");
        let default_list_id =
            default_quick_add_list_id(self.active_list_id.as_deref(), &self.data.lists);
        self.quick_add = Some(QuickAddState {
            input: String::new(),
            parsed,
            default_list_id,
        });
        operation::focus(quick_add_input_id())
    }

    pub(super) fn open_quick_add_details(&mut self) -> Task<Message> {
        if self.animations.overlay_closing(OverlayKind::QuickAdd) {
            return Task::none();
        }
        let Some(state) = self.quick_add.as_ref() else {
            return Task::none();
        };
        let input = state.input.clone();
        let default_list_id = state.default_list_id.clone();
        let parsed = self.parse_quick_add_input(&input);
        let draft = build_quick_add_draft(&parsed, &default_list_id, &self.data.lists, &self.today);
        self.quick_add = None;
        self.animations.cancel_overlay_close(OverlayKind::QuickAdd);
        let seed = TaskDialogSeed::from_draft(draft, &default_list_id);
        self.open_create_task_dialog(seed)
    }

    pub(super) fn close_quick_add(&mut self) -> Task<Message> {
        if self.quick_add.is_some() && !self.animations.overlay_closing(OverlayKind::QuickAdd) {
            self.animations.close_overlay(OverlayKind::QuickAdd);
        }
        Task::none()
    }

    pub(super) fn on_quick_add_input(&mut self, input: String) -> Task<Message> {
        let Some(state) = self.quick_add.as_ref() else {
            return Task::none();
        };
        if state.input == input {
            return Task::none();
        }
        let parsed = self.parse_quick_add_input(&input);
        if let Some(state) = self.quick_add.as_mut() {
            state.input = input;
            state.parsed = parsed;
        }
        Task::none()
    }

    pub(super) fn submit_quick_add(&mut self) -> Task<Message> {
        if self.animations.overlay_closing(OverlayKind::QuickAdd) {
            return Task::none();
        }
        let Some(state) = self.quick_add.as_ref() else {
            return Task::none();
        };
        let input = state.input.clone();
        let default_list_id = state.default_list_id.clone();
        let parsed = self.parse_quick_add_input(&input);
        let draft = build_quick_add_draft(&parsed, &default_list_id, &self.data.lists, &self.today);
        let Some(draft) = draft else {
            if let Some(state) = self.quick_add.as_mut() {
                state.parsed = parsed;
            }
            return Task::none();
        };
        let now = self.now_millis();
        create_task_in_place(&mut self.data, new_id("task"), draft, now);
        self.mark_dirty();
        self.close_quick_add()
    }

    /// Re-parse the current input after the local day or time context changes.
    pub(super) fn refresh_quick_add_parse(&mut self) {
        if let Some(input) = self.quick_add.as_ref().map(|state| state.input.clone()) {
            let parsed = self.parse_quick_add_input(&input);
            if let Some(state) = self.quick_add.as_mut() {
                state.parsed = parsed;
            }
        }
        self.refresh_quick_capture_parse();
    }
}
