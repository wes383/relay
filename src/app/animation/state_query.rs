use super::*;
use crate::logic::animation::{LIST_FLIP_DURATION, flip_initial_offset, flip_offset, progress};
use std::collections::HashMap;
use std::time::Instant;

impl AnimationState {
    pub(in crate::app) fn overlay_motion(&self, kind: OverlayKind) -> OverlayMotion {
        let slot = kind.index();
        OverlayMotion {
            progress: self.overlays[slot].value,
            closing: self.closing_overlays[slot],
        }
    }

    pub(in crate::app) fn animate_list_reorder(
        &mut self,
        old_ids: &[String],
        new_ids: &[String],
        row_pitch: f32,
        now: Instant,
    ) {
        let mut next = HashMap::new();
        for (new_index, id) in new_ids.iter().enumerate() {
            let Some(old_index) = old_ids.iter().position(|old| old == id) else {
                continue;
            };
            if old_index == new_index {
                if let Some(existing) = self.list_shifts.get(id)
                    && now.saturating_duration_since(existing.started) < LIST_FLIP_DURATION
                {
                    next.insert(id.clone(), existing.clone());
                }
                continue;
            }
            let current = self.list_offset(id, now);
            let from = flip_initial_offset(current, old_index, new_index, row_pitch);
            if from.abs() >= 0.5 {
                next.insert(id.clone(), ListShift { from, started: now });
            }
        }
        self.list_shifts = next;
    }

    pub(in crate::app) fn clear_list_shifts(&mut self) {
        self.list_shifts.clear();
    }

    pub(in crate::app) fn mobile_nav_progress(&self) -> f32 {
        self.mobile_content.value
    }

    pub(in crate::app) fn mobile_nav_backdrop(&self) -> f32 {
        self.mobile_backdrop.value
    }

    pub(in crate::app) fn task_sheet_progress(&self) -> f32 {
        self.task_content.value
    }

    pub(in crate::app) fn task_sheet_backdrop(&self) -> f32 {
        self.task_backdrop.value
    }

    pub(in crate::app) fn task_sheet_animating(&self) -> bool {
        self.task_content.is_animating() || self.task_backdrop.is_animating()
    }

    pub(in crate::app) fn lists_section_progress(&self) -> f32 {
        self.lists_section.value
    }

    pub(in crate::app) fn task_sheet_task_id(&self) -> Option<&str> {
        self.task_sheet_task_id.as_deref()
    }

    pub(in crate::app) fn sidebar_panel_progress(&self) -> f32 {
        self.sidebar_panel.value
    }

    pub(in crate::app) fn inspector_panel_progress(&self) -> f32 {
        self.inspector_panel.value
    }

    pub(in crate::app) fn inspector_panel_animating(&self) -> bool {
        self.inspector_panel.is_animating()
    }

    pub(in crate::app) fn inspector_task_id(&self) -> Option<&str> {
        self.inspector_task_id.as_deref()
    }

    pub(in crate::app) fn inspector_calendar_day(&self) -> Option<&str> {
        self.inspector_calendar_day.as_deref()
    }

    pub(in crate::app) fn is_animating(&self) -> bool {
        self.mobile_content.is_animating()
            || self.mobile_backdrop.is_animating()
            || self.task_content.is_animating()
            || self.task_backdrop.is_animating()
            || self.lists_section.is_animating()
            || self.group_reveals.values().any(Transition::is_animating)
            || self.sidebar_panel.is_animating()
            || self.inspector_panel.is_animating()
            || !self.list_shifts.is_empty()
            || self.overlays.iter().any(Transition::is_animating)
            || self.context_menu_close_deadline.is_some()
    }

    pub(in crate::app) fn list_offset(&self, list_id: &str, now: Instant) -> f32 {
        let Some(shift) = self.list_shifts.get(list_id) else {
            return 0.0;
        };
        let t = progress(
            now.saturating_duration_since(shift.started),
            LIST_FLIP_DURATION,
        );
        flip_offset(shift.from, t)
    }

    pub(in crate::app) fn list_row_offset(&self, list_id: &str) -> f32 {
        self.list_offset(list_id, self.last_update)
    }
}
