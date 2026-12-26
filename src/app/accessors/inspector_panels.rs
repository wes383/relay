use crate::app::RelayApp;
use crate::logic::layout::{self};
use crate::logic::workspace_data::Task;

impl RelayApp {
    pub fn inspector_open(&self) -> bool {
        self.selected_task().is_some()
            && !self.inspector_closing
            && layout::inspector_docked(self.tier())
    }

    pub fn calendar_day_docked(&self) -> bool {
        self.calendar_day.is_some()
            && !self.inspector_closing
            && layout::inspector_docked(self.tier())
    }

    pub fn inspector_closing(&self) -> bool {
        self.inspector_closing
    }

    pub fn inspector_panel_progress(&self) -> f32 {
        self.animations.inspector_panel_progress()
    }

    pub fn calendar_day_panel_date(&self) -> Option<&str> {
        self.calendar_day
            .as_deref()
            .or_else(|| self.animations.inspector_calendar_day())
    }

    pub fn sidebar_panel_progress(&self) -> f32 {
        self.animations.sidebar_panel_progress()
    }

    pub fn mobile_nav_open(&self) -> bool {
        self.mobile_nav_open && self.tier() == crate::logic::layout::LayoutTier::Narrow
    }

    pub fn mobile_nav_progress(&self) -> f32 {
        self.animations.mobile_nav_progress()
    }

    pub fn mobile_nav_backdrop(&self) -> f32 {
        self.animations.mobile_nav_backdrop()
    }

    pub fn list_drag_active(&self) -> bool {
        self.list_drag.as_ref().is_some_and(|drag| drag.dragging)
    }

    pub fn task_sheet_open(&self) -> bool {
        self.task_sheet_open
            && !layout::inspector_docked(self.tier())
            && (self.selected_task().is_some() || self.calendar_day.is_some())
    }

    /// True while the non-docked calendar day panel owns the side sheet.
    pub fn calendar_day_sheet(&self) -> bool {
        !layout::inspector_docked(self.tier())
            && self.selected_task().is_none()
            && self.calendar_day.is_some()
    }

    pub fn task_sheet_progress(&self) -> f32 {
        self.animations.task_sheet_progress()
    }

    pub fn task_sheet_backdrop(&self) -> f32 {
        self.animations.task_sheet_backdrop()
    }

    pub fn inspector_display_task(&self) -> Option<&Task> {
        if let Some(task) = self.selected_task() {
            return Some(task);
        }
        let id = self
            .animations
            .inspector_task_id()
            .or_else(|| self.animations.task_sheet_task_id())?;
        self.data.tasks.iter().find(|task| task.id == id)
    }

    pub fn selected_task_id(&self) -> Option<&str> {
        self.selected_task_id.as_deref()
    }

    pub fn active_nav(&self) -> crate::logic::workspace_data::NavId {
        self.active_nav
    }

    pub fn active_list_id(&self) -> Option<&str> {
        self.active_list_id.as_deref()
    }

    pub fn lists_collapsed(&self) -> bool {
        self.lists_collapsed
    }

    pub fn lists_section_progress(&self) -> f32 {
        self.animations.lists_section_progress()
    }

    /// Height-reveal progress (0..1) for a list-view group body; untoggled
    /// groups report their resting state (`expanded`).
    pub fn group_reveal_progress(&self, group_id: &str, expanded: bool) -> f32 {
        self.animations
            .group_reveal_value(group_id)
            .unwrap_or(if expanded { 1.0 } else { 0.0 })
    }

    pub fn list_row_offset(&self, list_id: &str) -> f32 {
        self.animations.list_row_offset(list_id)
    }
}
