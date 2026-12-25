use super::*;
use crate::logic::animation::{
    BACKDROP_CLOSE_DURATION, BACKDROP_DURATION, Curve, LIST_FLIP_DURATION, MENU_CLOSE_DURATION,
    MENU_DURATION, OVERLAY_CLOSE_DURATION, OVERLAY_DURATION, PANEL_CLOSE_DURATION, PANEL_DURATION,
    SHEET_CLOSE_DURATION, SHEET_DURATION, SIDEBAR_SECTION_CLOSE_DURATION, SIDEBAR_SECTION_DURATION,
};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

fn is_menu_overlay(kind: OverlayKind) -> bool {
    matches!(kind, OverlayKind::ContextMenu | OverlayKind::AnchoredMenu)
}

impl AnimationState {
    pub(in crate::app) fn new(sidebar_open: bool, inspector_open: bool) -> Self {
        Self {
            mobile_content: Transition::new(0.0),
            mobile_backdrop: Transition::new(0.0),
            task_content: Transition::new(0.0),
            task_backdrop: Transition::new(0.0),
            lists_section: Transition::new(1.0),
            sidebar_panel: Transition::new(if sidebar_open { 1.0 } else { 0.0 }),
            inspector_panel: Transition::new(if inspector_open { 1.0 } else { 0.0 }),
            inspector_task_id: None,
            inspector_calendar_day: None,
            list_shifts: HashMap::new(),
            task_sheet_task_id: None,
            overlays: OVERLAY_KINDS
                .into_iter()
                .map(|kind| (kind, Transition::new(0.0)))
                .collect(),
            closing_overlays: HashSet::new(),
            anchored_signature: None,
            anchored_watch_until: Instant::now(),
            last_update: Instant::now(),
        }
    }

    pub(in crate::app) fn watch_anchored_overlays(&mut self, signature: u64, now: Instant) {
        match self.anchored_signature {
            None => self.anchored_signature = Some(signature),
            Some(previous) if previous != signature => {
                self.anchored_signature = Some(signature);
                self.anchored_watch_until = now + ANCHORED_MOTION_TAIL;
            }
            Some(_) => {}
        }
    }

    pub(in crate::app) fn sync(
        &mut self,
        inputs: AnimationInputs<'_>,
        now: Instant,
    ) -> Vec<OverlayKind> {
        self.last_update = now;
        let mobile = if inputs.mobile_open { 1.0 } else { 0.0 };
        let mobile_sheet = if inputs.mobile_open {
            SHEET_DURATION
        } else {
            SHEET_CLOSE_DURATION
        };
        let mobile_backdrop_duration = if inputs.mobile_open {
            BACKDROP_DURATION
        } else {
            BACKDROP_CLOSE_DURATION
        };
        self.mobile_content
            .sync(mobile, now, mobile_sheet, Curve::Sheet);
        self.mobile_backdrop
            .sync(mobile, now, mobile_backdrop_duration, Curve::Linear);

        let task = if inputs.task_open { 1.0 } else { 0.0 };
        let task_sheet = if inputs.task_open {
            SHEET_DURATION
        } else {
            SHEET_CLOSE_DURATION
        };
        let task_backdrop_duration = if inputs.task_open {
            BACKDROP_DURATION
        } else {
            BACKDROP_CLOSE_DURATION
        };
        self.task_content.sync(task, now, task_sheet, Curve::Sheet);
        self.task_backdrop
            .sync(task, now, task_backdrop_duration, Curve::Linear);
        if inputs.task_open {
            if self.task_sheet_task_id.as_deref() != inputs.selected_task {
                self.task_sheet_task_id = inputs.selected_task.map(str::to_owned);
            }
        } else if inputs.was_sheet_open && self.task_sheet_task_id.is_none() {
            self.task_sheet_task_id = inputs.previous_task.map(str::to_owned);
        }
        if !inputs.task_open
            && !self.task_content.is_animating()
            && !self.task_backdrop.is_animating()
            && self.task_content.value <= 0.0
        {
            self.task_sheet_task_id = None;
        }

        let expanded = if inputs.lists_collapsed { 0.0 } else { 1.0 };
        let section_duration = if inputs.lists_collapsed {
            SIDEBAR_SECTION_CLOSE_DURATION
        } else {
            SIDEBAR_SECTION_DURATION
        };
        self.lists_section
            .sync(expanded, now, section_duration, Curve::Sidebar);

        let sidebar = if inputs.sidebar_open { 1.0 } else { 0.0 };
        let sidebar_duration = if inputs.sidebar_open {
            PANEL_DURATION
        } else {
            PANEL_CLOSE_DURATION
        };
        self.sidebar_panel
            .sync(sidebar, now, sidebar_duration, Curve::Sidebar);

        let inspector = if inputs.inspector_open { 1.0 } else { 0.0 };
        let inspector_duration = if inputs.inspector_open {
            PANEL_DURATION
        } else {
            PANEL_CLOSE_DURATION
        };
        self.inspector_panel
            .sync(inspector, now, inspector_duration, Curve::Sidebar);
        if let Some(day) = inputs.calendar_day {
            if self.inspector_calendar_day.as_deref() != Some(day) {
                self.inspector_calendar_day = Some(day.to_owned());
            }
            self.inspector_task_id = None;
        } else if let Some(task) = inputs.selected_task {
            if self.inspector_task_id.as_deref() != Some(task) {
                self.inspector_task_id = Some(task.to_owned());
            }
            self.inspector_calendar_day = None;
        }
        if !self.inspector_panel.is_animating() && self.inspector_panel.value <= 0.0 {
            self.inspector_task_id = None;
            self.inspector_calendar_day = None;
        }

        self.list_shifts
            .retain(|_, shift| now.saturating_duration_since(shift.started) < LIST_FLIP_DURATION);

        let mut finished = Vec::new();
        for (kind, open) in inputs.overlays {
            let closing = self.closing_overlays.contains(&kind);
            let target = if open && !closing { 1.0 } else { 0.0 };
            let transition = self
                .overlays
                .entry(kind)
                .or_insert_with(|| Transition::new(0.0));
            let duration = if target >= 1.0 {
                if is_menu_overlay(kind) {
                    MENU_DURATION
                } else {
                    OVERLAY_DURATION
                }
            } else if is_menu_overlay(kind) {
                MENU_CLOSE_DURATION
            } else {
                OVERLAY_CLOSE_DURATION
            };
            transition.sync(target, now, duration, Curve::Overlay);
            if closing && !transition.is_animating() && transition.value <= 0.0 {
                self.closing_overlays.remove(&kind);
                finished.push(kind);
            }
        }
        finished
    }

    pub(in crate::app) fn close_overlay(&mut self, kind: OverlayKind) {
        self.closing_overlays.insert(kind);
        // A close requested before the first open frame advanced `value` (e.g.
        // Esc within one OS timer tick of open) would otherwise stay at 0.0,
        // satisfy the immediate-finish check in `sync`, and never close.
        let transition = self
            .overlays
            .entry(kind)
            .or_insert_with(|| Transition::new(0.0));
        if transition.value <= 1.0e-2 {
            // Reset base fields consistently so `sync` -> `advance` (which
            // recomputes `value` from `from/target/started`) cannot overwrite
            // this floor before starting the close transition.
            transition.value = 1.0e-2;
            transition.from = 1.0e-2;
            transition.target = 1.0e-2;
            transition.started = None;
        }
    }

    pub(in crate::app) fn cancel_overlay_close(&mut self, kind: OverlayKind) {
        self.closing_overlays.remove(&kind);
    }

    pub(in crate::app) fn overlay_closing(&self, kind: OverlayKind) -> bool {
        self.closing_overlays.contains(&kind)
    }
}
