//! Resize drag state machine for the sidebar and docked inspector.

use super::RelayApp;
use crate::logic::layout::{self, ResizeTarget};

#[derive(Debug, Clone, Copy)]
pub(super) struct ResizeDrag {
    pub(super) target: ResizeTarget,
    start_x: f32,
    start_width: u16,
}

impl RelayApp {
    pub(super) fn begin_resize(&mut self, target: ResizeTarget, start_x: f32) {
        if self.can_resize(target) && !self.any_drag_session_active() {
            let start_width = if target == ResizeTarget::Sidebar && self.layout.sidebar_collapsed {
                layout::SIDEBAR_COLLAPSED_WIDTH
            } else {
                self.panel_width(target)
            };
            self.resize_drag = Some(ResizeDrag {
                target,
                start_x,
                start_width,
            });
        }
    }

    pub(super) fn update_resize(&mut self, x: f32) {
        let Some(drag) = self.resize_drag else {
            return;
        };
        if drag.target == ResizeTarget::Sidebar {
            let collapsed = self.layout.sidebar_collapsed;
            if layout::sidebar_overdrag(collapsed, drag.start_width, drag.start_x, x).is_some() {
                self.resize_drag = None;
                self.toggle_sidebar();
                return;
            }
            if collapsed {
                return;
            }
        }
        let width = layout::resized_width(drag.target, drag.start_width, drag.start_x, x);
        if self.set_panel_width(drag.target, width) {
            self.mark_dirty();
        }
    }

    pub(super) fn finish_resize(&mut self) {
        if self.resize_drag.take().is_some() {
            self.mark_dirty();
        }
    }

    pub(super) fn cancel_resize(&mut self) {
        let Some(drag) = self.resize_drag.take() else {
            return;
        };
        // A drag that began while collapsed never changes the stored expanded
        // width; its start width is the collapsed width (0, no rail).
        if drag.target == ResizeTarget::Sidebar && self.layout.sidebar_collapsed {
            return;
        }
        if self.set_panel_width(drag.target, drag.start_width) {
            self.mark_dirty();
        }
    }

    pub(super) fn enforce_resize_eligibility(&mut self) {
        if let Some(drag) = self.resize_drag
            && !self.can_resize(drag.target)
        {
            self.cancel_resize();
        }
    }

    fn can_resize(&self, target: ResizeTarget) -> bool {
        match target {
            ResizeTarget::Sidebar => layout::sidebar_visible(self.tier()),
            ResizeTarget::Inspector => self.inspector_open() || self.calendar_day_docked(),
        }
    }

    fn panel_width(&self, target: ResizeTarget) -> u16 {
        match target {
            ResizeTarget::Sidebar => self.layout.sidebar_width,
            ResizeTarget::Inspector => self.layout.inspector_width,
        }
    }

    fn set_panel_width(&mut self, target: ResizeTarget, width: u16) -> bool {
        let slot = match target {
            ResizeTarget::Sidebar => &mut self.layout.sidebar_width,
            ResizeTarget::Inspector => &mut self.layout.inspector_width,
        };
        if *slot == width {
            false
        } else {
            *slot = width;
            true
        }
    }
}
