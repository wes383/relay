//! Sidebar list drag state: 5 px threshold and working-order preview.
//!
//! Domain `data.lists` is only mutated on drop commit. During preview and cancel
//! the sidebar renders `ListDrag::working_order`, so a debounced autosave firing
//! mid-drag can never persist an uncommitted or cancelled list order.

use std::time::Instant;

use iced::Point;

use super::RelayApp;
use crate::logic::drag::{Point2, exceeds_drag_threshold};
use crate::logic::task_mutations::{ListDropPosition, reorder_id_order, restore_list_order};
use crate::logic::workspace_data::ListMeta;

#[derive(Debug, Clone)]
pub(super) struct ListDrag {
    list_id: String,
    initial_order: Vec<String>,
    working_order: Vec<String>,
    start_cursor: Point,
    row_pitch: f32,
    pub(super) dragging: bool,
}

impl RelayApp {
    pub(super) fn begin_list_drag(&mut self, list_id: &str, row_pitch: f32, cursor: Point) {
        if self.any_drag_session_active()
            || self.modal_open()
            || !self.data.lists.iter().any(|list| list.id == list_id)
        {
            return;
        }
        let initial_order: Vec<String> =
            self.data.lists.iter().map(|list| list.id.clone()).collect();
        self.sidebar_hovered_list = None;
        self.list_drag = Some(ListDrag {
            list_id: list_id.to_owned(),
            initial_order: initial_order.clone(),
            working_order: initial_order,
            start_cursor: cursor,
            row_pitch,
            dragging: false,
        });
    }

    pub(super) fn update_list_drag(&mut self, position: Point) {
        let Some(drag) = self.list_drag.as_mut() else {
            return;
        };
        if !drag.dragging
            && exceeds_drag_threshold(
                Point2::new(drag.start_cursor.x, drag.start_cursor.y),
                Point2::new(position.x, position.y),
            )
        {
            drag.dragging = true;
        }
        if drag.dragging {
            self.context_menu = None;
            self.toolbar_menu = None;
            self.list_menu_open = None;
            self.settings_menu = None;
            self.calendar_unscheduled_open = false;
        }
    }

    pub(super) fn list_row_hover(&mut self, target_id: &str, before: bool) {
        let Some(drag) = self.list_drag.as_ref().filter(|drag| drag.dragging) else {
            return;
        };
        if drag.list_id == target_id {
            return;
        }
        let position = if before {
            ListDropPosition::Before
        } else {
            ListDropPosition::After
        };
        let Some(next) = reorder_id_order(&drag.working_order, &drag.list_id, target_id, position)
        else {
            return;
        };
        if next == drag.working_order {
            return;
        }
        let row_pitch = drag.row_pitch;
        let old_ids = drag.working_order.clone();
        self.animations
            .animate_list_reorder(&old_ids, &next, row_pitch, Instant::now());
        if let Some(drag) = self.list_drag.as_mut() {
            drag.working_order = next;
        }
    }

    pub(super) fn finish_list_drag(&mut self) {
        let Some(drag) = self.list_drag.take() else {
            return;
        };
        if !drag.dragging {
            self.select_list(&drag.list_id);
            return;
        }
        if drag.working_order != drag.initial_order {
            self.data.lists = restore_list_order(&self.data.lists, &drag.working_order);
            self.mark_dirty();
        }
        self.animations.clear_list_shifts();
    }

    pub(super) fn cancel_list_drag(&mut self) {
        if self.list_drag.take().is_some() {
            // Domain lists were never touched during preview; only discard UI state.
            self.animations.clear_list_shifts();
        }
    }

    /// List sequence rendered by the sidebar (working order during an active drag).
    pub fn sidebar_display_lists(&self) -> Vec<&ListMeta> {
        let Some(drag) = self.list_drag.as_ref().filter(|drag| drag.dragging) else {
            return self.data.lists.iter().collect();
        };
        let mut ordered = Vec::with_capacity(self.data.lists.len());
        let mut used = vec![false; self.data.lists.len()];
        for id in &drag.working_order {
            if let Some((index, list)) = self
                .data
                .lists
                .iter()
                .enumerate()
                .find(|(index, list)| !used[*index] && list.id == *id)
            {
                used[index] = true;
                ordered.push(list);
            }
        }
        for (index, list) in self.data.lists.iter().enumerate() {
            if !used[index] {
                ordered.push(list);
            }
        }
        ordered
    }
}
