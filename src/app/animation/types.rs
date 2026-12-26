use crate::logic::animation::{Curve, progress};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Modal-like overlays whose enter/exit transitions are driven by app state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayKind {
    ListDialog,
    DeleteListDialog,
    TaskDialog,
    DeleteTaskDialog,
    CommandPalette,
    QuickAdd,
    ContextMenu,
    /// Group-fade progress shared by anchored menus, selects, popovers, and
    /// date pickers (their slide/visibility stays widget-owned).
    AnchoredMenu,
}

impl OverlayKind {
    /// Dense slot for array-indexed transition storage (no hashing on update).
    pub(in crate::app::animation) const fn index(self) -> usize {
        match self {
            Self::ListDialog => 0,
            Self::DeleteListDialog => 1,
            Self::TaskDialog => 2,
            Self::DeleteTaskDialog => 3,
            Self::CommandPalette => 4,
            Self::QuickAdd => 5,
            Self::ContextMenu => 6,
            Self::AnchoredMenu => 7,
        }
    }

    pub(in crate::app::animation) const fn is_menu(self) -> bool {
        matches!(self, Self::ContextMenu | Self::AnchoredMenu)
    }
}

pub(in crate::app::animation) const OVERLAY_KINDS: [OverlayKind; 8] = [
    OverlayKind::ListDialog,
    OverlayKind::DeleteListDialog,
    OverlayKind::TaskDialog,
    OverlayKind::DeleteTaskDialog,
    OverlayKind::CommandPalette,
    OverlayKind::QuickAdd,
    OverlayKind::ContextMenu,
    OverlayKind::AnchoredMenu,
];

pub(in crate::app::animation) const OVERLAY_COUNT: usize = OVERLAY_KINDS.len();

/// Keep frame ticks alive slightly longer than the longest menu transition
/// (140 ms) so widget-owned anchored motion finishes smoothly.
pub(in crate::app::animation) const ANCHORED_MOTION_TAIL: Duration = Duration::from_millis(200);

/// Current motion state exposed to overlay layers while rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayMotion {
    pub progress: f32,
    pub closing: bool,
}

#[derive(Debug, Clone)]
pub(in crate::app::animation) struct Transition {
    pub(super) value: f32,
    pub(super) target: f32,
    pub(super) from: f32,
    pub(super) started: Option<Instant>,
    pub(super) duration: Duration,
    pub(super) curve: Curve,
}

#[derive(Debug, Clone)]
pub(in crate::app::animation) struct ListShift {
    pub(super) from: f32,
    pub(super) started: Instant,
}

#[derive(Debug)]
pub(in crate::app) struct AnimationState {
    pub(super) mobile_content: Transition,
    pub(super) mobile_backdrop: Transition,
    pub(super) task_content: Transition,
    pub(super) task_backdrop: Transition,
    pub(super) lists_section: Transition,
    pub(super) sidebar_panel: Transition,
    pub(super) inspector_panel: Transition,
    pub(super) inspector_task_id: Option<String>,
    pub(super) inspector_calendar_day: Option<String>,
    pub(super) list_shifts: HashMap<String, ListShift>,
    pub(super) task_sheet_task_id: Option<String>,
    pub(super) overlays: [Transition; OVERLAY_COUNT],
    pub(super) closing_overlays: [bool; OVERLAY_COUNT],
    pub(super) anchored_signature: Option<u64>,
    pub(super) anchored_watch_until: Instant,
    pub(super) last_update: Instant,
}

pub(in crate::app) struct AnimationInputs<'a> {
    pub mobile_open: bool,
    pub task_open: bool,
    pub lists_collapsed: bool,
    pub sidebar_open: bool,
    pub inspector_open: bool,
    pub selected_task: Option<&'a str>,
    pub previous_task: Option<&'a str>,
    pub calendar_day: Option<&'a str>,
    pub was_sheet_open: bool,
    pub overlays: [(OverlayKind, bool); 8],
}

impl Transition {
    pub(super) fn new(value: f32) -> Self {
        Self {
            value,
            target: value,
            from: value,
            started: None,
            duration: Duration::ZERO,
            curve: Curve::Linear,
        }
    }

    pub(super) fn sync(&mut self, target: f32, now: Instant, duration: Duration, curve: Curve) {
        self.advance(now);
        if (self.target - target).abs() > 1.0e-4 {
            self.from = self.value;
            self.target = target;
            self.duration = duration;
            self.curve = curve;
            if (self.from - target).abs() < 1.0e-3 {
                self.value = target;
                self.started = None;
            } else {
                self.started = Some(now);
            }
        }
    }

    pub(super) fn advance(&mut self, now: Instant) {
        let Some(start) = self.started else {
            return;
        };
        let t = progress(now.saturating_duration_since(start), self.duration);
        if t >= 1.0 {
            self.value = self.target;
            self.started = None;
        } else {
            let eased = self.curve.evaluate(t);
            self.value = self.from + (self.target - self.from) * eased;
        }
    }

    pub(super) fn is_animating(&self) -> bool {
        self.started.is_some()
    }
}
