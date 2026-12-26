use super::*;
use crate::logic::animation::{
    BACKDROP_CLOSE_DURATION, BACKDROP_DURATION, Curve, LIST_FLIP_DURATION, MENU_CLOSE_DURATION,
    OVERLAY_CLOSE_DURATION, OVERLAY_DURATION, PANEL_CLOSE_DURATION, PANEL_DURATION,
    SHEET_CLOSE_DURATION, SHEET_DURATION, SIDEBAR_SECTION_CLOSE_DURATION, SIDEBAR_SECTION_DURATION,
};
use std::collections::HashMap;
use std::time::Instant;

impl AnimationState {
    pub(in crate::app) fn new(sidebar_open: bool, inspector_open: bool) -> Self {
        Self {
            mobile_content: Transition::new(0.0),
            mobile_backdrop: Transition::new(0.0),
            task_content: Transition::new(0.0),
            task_backdrop: Transition::new(0.0),
            lists_section: Transition::new(1.0),
            group_reveals: HashMap::new(),
            sidebar_panel: Transition::new(if sidebar_open { 1.0 } else { 0.0 }),
            inspector_panel: Transition::new(if inspector_open { 1.0 } else { 0.0 }),
            inspector_task_id: None,
            inspector_calendar_day: None,
            list_shifts: HashMap::new(),
            task_sheet_task_id: None,
            overlays: std::array::from_fn(|_| Transition::new(0.0)),
            closing_overlays: [false; OVERLAY_COUNT],
            context_menu_close_deadline: None,
            last_update: Instant::now(),
        }
    }

    pub(in crate::app) fn start_context_menu_close(&mut self, now: Instant) {
        self.context_menu_close_deadline = Some(now + MENU_CLOSE_DURATION);
    }

    pub(in crate::app) fn cancel_context_menu_close(&mut self) {
        self.context_menu_close_deadline = None;
    }

    pub(in crate::app) fn sync_context_menu_deadline(
        &mut self,
        closing: bool,
        now: Instant,
    ) -> bool {
        if !closing {
            self.context_menu_close_deadline = None;
            return false;
        }
        if self
            .context_menu_close_deadline
            .is_some_and(|deadline| now >= deadline)
        {
            self.context_menu_close_deadline = None;
            return true;
        }
        false
    }

    pub(in crate::app) fn sync(
        &mut self,
        inputs: AnimationInputs<'_>,
        now: Instant,
    ) -> Vec<OverlayKind> {
        self.last_update = now;
        self.advance_group_reveals(now);
        if self.is_idle(&inputs, now) {
            return Vec::new();
        }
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
            let slot = kind.index();
            let closing = self.closing_overlays[slot];
            let target = if open && !closing { 1.0 } else { 0.0 };
            let transition = &mut self.overlays[slot];
            let duration = if target >= 1.0 {
                OVERLAY_DURATION
            } else {
                OVERLAY_CLOSE_DURATION
            };
            transition.sync(target, now, duration, Curve::Overlay);
            if closing && !transition.is_animating() && transition.value <= 0.0 {
                self.closing_overlays[slot] = false;
                finished.push(kind);
            }
        }
        finished
    }

    /// True when every transition is already settled at its input target and
    /// no watcher, closing overlay, or list shift needs servicing, letting
    /// `sync` skip all per-transition work on idle updates.
    pub(in crate::app::animation) fn is_idle(
        &self,
        inputs: &AnimationInputs<'_>,
        _now: Instant,
    ) -> bool {
        if self.context_menu_close_deadline.is_some() {
            return false;
        }
        if !self.list_shifts.is_empty() || self.closing_overlays.contains(&true) {
            return false;
        }
        if !settled(&self.mobile_content, inputs.mobile_open)
            || !settled(&self.mobile_backdrop, inputs.mobile_open)
            || !settled(&self.task_content, inputs.task_open)
            || !settled(&self.task_backdrop, inputs.task_open)
            || !settled(&self.lists_section, !inputs.lists_collapsed)
            || !settled(&self.sidebar_panel, inputs.sidebar_open)
            || !settled(&self.inspector_panel, inputs.inspector_open)
        {
            return false;
        }
        let task_sheet_id = if inputs.task_open {
            inputs.selected_task
        } else {
            None
        };
        if self.task_sheet_task_id.as_deref() != task_sheet_id {
            return false;
        }
        if let Some(day) = inputs.calendar_day {
            if self.inspector_calendar_day.as_deref() != Some(day)
                || self.inspector_task_id.is_some()
            {
                return false;
            }
        } else if let Some(task) = inputs.selected_task
            && (self.inspector_task_id.as_deref() != Some(task)
                || self.inspector_calendar_day.is_some())
        {
            return false;
        }
        if self.inspector_panel.value <= 0.0
            && (self.inspector_task_id.is_some() || self.inspector_calendar_day.is_some())
        {
            return false;
        }
        inputs
            .overlays
            .iter()
            .all(|&(kind, open)| settled(&self.overlays[kind.index()], open))
    }

    pub(in crate::app) fn close_overlay(&mut self, kind: OverlayKind) {
        let slot = kind.index();
        self.closing_overlays[slot] = true;
        // A close requested before the first open frame advanced `value` (e.g.
        // Esc within one OS timer tick of open) would otherwise stay at 0.0,
        // satisfy the immediate-finish check in `sync`, and never close.
        let transition = &mut self.overlays[slot];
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
        self.closing_overlays[kind.index()] = false;
    }

    pub(in crate::app) fn overlay_closing(&self, kind: OverlayKind) -> bool {
        self.closing_overlays[kind.index()]
    }
}

/// A transition counts as settled when it is not animating and both its value
/// and target already equal `open` (1.0) or closed (0.0).
fn settled(transition: &Transition, open: bool) -> bool {
    let target = if open { 1.0 } else { 0.0 };
    !transition.is_animating()
        && (transition.target - target).abs() <= 1.0e-4
        && (transition.value - target).abs() <= 1.0e-4
}
