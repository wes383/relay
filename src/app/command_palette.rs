//! Command palette state and actions.

use iced::Task;
use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::{Id, operation};

use super::Message;
use super::RelayApp;
use super::animation::OverlayKind;
use crate::logic::command_palette::{list_scroll_offset, palette_geometry};
use crate::logic::task_search::search_task_indices;
use crate::logic::workspace_data::{NavId, TabId};

pub const COMMAND_PALETTE_INPUT_ID: &str = "command-palette-search";
pub const COMMAND_PALETTE_LIST_ID: &str = "command-palette-list";

pub fn command_palette_input_id() -> Id {
    Id::new(COMMAND_PALETTE_INPUT_ID)
}

pub fn command_palette_list_id() -> Id {
    Id::new(COMMAND_PALETTE_LIST_ID)
}

#[derive(Debug, Default)]
pub struct CommandPaletteState {
    pub query: String,
    pub selected: usize,
    scroll_offset: f32,
    results: Option<Vec<usize>>,
    results_epoch: u64,
}

fn scroll_list_to(offset: f32) -> Task<Message> {
    operation::scroll_to(
        command_palette_list_id(),
        AbsoluteOffset {
            x: None,
            y: Some(offset),
        },
    )
}

impl RelayApp {
    pub(super) fn open_command_palette(&mut self) -> Task<Message> {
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
        self.animations
            .cancel_overlay_close(OverlayKind::CommandPalette);
        self.command_palette = Some(CommandPaletteState::default());
        operation::focus(command_palette_input_id())
    }

    pub(super) fn close_command_palette(&mut self) {
        if self.command_palette.is_some()
            && !self.animations.overlay_closing(OverlayKind::CommandPalette)
        {
            self.animations.close_overlay(OverlayKind::CommandPalette);
        }
    }

    pub(super) fn on_command_palette_query(&mut self, query: String) -> Task<Message> {
        let Some(state) = self.command_palette.as_mut() else {
            return Task::none();
        };
        state.results = None;
        state.query = query;
        state.selected = 0;
        state.scroll_offset = 0.0;
        scroll_list_to(0.0)
    }

    pub(super) fn refresh_command_palette_results(&mut self) {
        let epoch = self.data_epoch;
        let Some(state) = self.command_palette.as_ref() else {
            return;
        };
        if state.results.is_some() && state.results_epoch == epoch {
            return;
        }
        let indices = search_task_indices(&self.data.tasks, &state.query);
        if let Some(state) = self.command_palette.as_mut() {
            state.results = Some(indices);
            state.results_epoch = epoch;
        }
    }

    /// Cached matching task indices for the open palette when fresh for `data_epoch`.
    pub fn command_palette_result_indices(&self) -> Option<&[usize]> {
        let state = self.command_palette.as_ref()?;
        let indices = state.results.as_deref()?;
        (state.results_epoch == self.data_epoch).then_some(indices)
    }

    /// Uncached search for the open palette query; used only when the cache is cold.
    pub fn command_palette_search_indices(&self) -> Vec<usize> {
        self.command_palette
            .as_ref()
            .map(|state| search_task_indices(&self.data.tasks, &state.query))
            .unwrap_or_default()
    }

    pub fn command_palette_results(&self) -> Vec<&crate::logic::workspace_data::Task> {
        let indices = match self.command_palette_result_indices() {
            Some(indices) => std::borrow::Cow::Borrowed(indices),
            None => std::borrow::Cow::Owned(self.command_palette_search_indices()),
        };
        indices
            .iter()
            .filter_map(|&index| self.data.tasks.get(index))
            .collect()
    }

    pub(super) fn hover_command_palette(&mut self, index: usize) {
        self.refresh_command_palette_results();
        let Some(state) = self.command_palette.as_mut() else {
            return;
        };
        let count = state.results.as_ref().map_or(0, Vec::len);
        if count > 0 {
            state.selected = index.min(count - 1);
        }
    }

    pub(super) fn move_command_palette_selection(&mut self, delta: i32) -> Task<Message> {
        let geometry = palette_geometry(self.window_width, self.window_height);
        self.refresh_command_palette_results();
        let Some(state) = self.command_palette.as_mut() else {
            return Task::none();
        };
        let count = state.results.as_ref().map_or(0, Vec::len);
        if count == 0 {
            state.selected = 0;
            return Task::none();
        }
        let current = state.selected.min(count - 1) as i32;
        let next = (current + delta).clamp(0, count as i32 - 1) as usize;
        state.selected = next;
        let offset = list_scroll_offset(geometry.list_max_height, count, next, state.scroll_offset);
        if (offset - state.scroll_offset).abs() < 0.01 {
            return Task::none();
        }
        state.scroll_offset = offset;
        scroll_list_to(offset)
    }

    pub(super) fn submit_command_palette(&mut self) -> Task<Message> {
        if self.animations.overlay_closing(OverlayKind::CommandPalette) {
            return Task::none();
        }
        self.refresh_command_palette_results();
        let Some(state) = self.command_palette.as_ref() else {
            return Task::none();
        };
        let task_id = state.results.as_ref().and_then(|indices| {
            let selected = state.selected.min(indices.len().saturating_sub(1));
            indices
                .get(selected)
                .and_then(|&index| self.data.tasks.get(index))
        });
        let Some(task_id) = task_id.map(|task| task.id.clone()) else {
            return Task::none();
        };
        self.select_command_palette_task(&task_id)
    }

    pub(super) fn select_command_palette_task(&mut self, task_id: &str) -> Task<Message> {
        let Some(done) = self
            .data
            .tasks
            .iter()
            .find(|task| task.id == task_id)
            .map(|task| task.done)
        else {
            return Task::none();
        };
        self.close_command_palette();
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.calendar_hovered_task = None;
        self.prepare_task_switch();
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.settings_open = false;
        self.settings_menu = None;
        self.active_nav = if done {
            NavId::Completed
        } else {
            NavId::MyTasks
        };
        self.active_list_id = None;
        self.active_tab = TabId::All;
        self.remember_last_visited();
        self.inspector_closing = false;
        self.selected_task_id = Some(task_id.to_owned());
        self.task_sheet_open = !crate::logic::layout::inspector_docked(self.tier());
        self.scroll_timeline_to_focus()
    }
}
