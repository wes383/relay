//! Modal input focus trap and non-modal Tab entry into the sidebar focus ring.

use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{Focusable, Operation, Outcome};
use iced::widget::operation;
use iced::{Rectangle, Task};

use super::animation::OverlayKind;
use super::command_palette::command_palette_input_id;
use super::quick_add::quick_add_input_id;
use super::sidebar::list_name_input_id;
use super::task_dialog::{task_dialog_description_id, task_dialog_title_id};
use super::{Message, RelayApp};
use crate::logic::keyboard::next_ring_index;

/// Always finishes with `Outcome::Some(...)`, so `Task::then` runs even when
/// focus currently sits outside every target in the ring.
struct RingFocusQuery {
    targets: Vec<Id>,
    found: Option<usize>,
}

impl Operation<Option<usize>> for RingFocusQuery {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Option<usize>>)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if let Some(id) = id
            && state.is_focused()
            && let Some(pos) = self.targets.iter().position(|target| target == id)
        {
            self.found = Some(pos);
        }
    }

    fn finish(&self) -> Outcome<Option<usize>> {
        Outcome::Some(self.found)
    }
}

impl RelayApp {
    /// Returns `Some(ring)` when a modal gate/dialog is open (empty ring traps Tab
    /// inside that modal instead of letting it reach background inputs).
    fn modal_focus_ring(&self) -> Option<Vec<Id>> {
        if self.recovery.is_some() || self.close_flush_failed.is_some() {
            return Some(Vec::new());
        }
        if self.palette_keys_active() {
            return Some(vec![command_palette_input_id()]);
        }
        if self.quick_add.is_some() && !self.animations.overlay_closing(OverlayKind::QuickAdd) {
            return Some(vec![quick_add_input_id()]);
        }
        if self.task_dialog.is_some() && !self.animations.overlay_closing(OverlayKind::TaskDialog) {
            return Some(vec![task_dialog_title_id(), task_dialog_description_id()]);
        }
        if self.list_dialog.is_some() && !self.animations.overlay_closing(OverlayKind::ListDialog) {
            return Some(vec![list_name_input_id()]);
        }
        if self.pending_delete_task.is_some() || self.pending_delete_list.is_some() {
            return Some(Vec::new());
        }
        None
    }

    pub(super) fn handle_focus_cycle(&mut self, backwards: bool) -> Task<Message> {
        self.keyboard_modality = true;
        if let Some(ring) = self.modal_focus_ring() {
            if ring.is_empty() {
                return Task::none();
            }
            if ring.len() == 1 {
                return operation::focus(ring[0].clone());
            }
            let len = ring.len();
            return iced::advanced::widget::operate(RingFocusQuery {
                targets: ring.clone(),
                found: None,
            })
            .then(move |current: Option<usize>| {
                let next = next_ring_index(len, current, backwards).unwrap_or(0);
                operation::focus(ring[next].clone())
            });
        }
        self.step_sidebar_focus_or_enter(backwards);
        Task::none()
    }
}
