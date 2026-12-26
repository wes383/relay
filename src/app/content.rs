//! Content view state: list tabs, grouping, sorting, and selection.

use super::RelayApp;
use crate::logic::workspace_data::{GroupBy, NavId, SortKey, TabId, ViewMode};
use crate::logic::workspace_view::first_tab_candidate_task;
use crate::logic::workspace_view::{
    WorkspaceView, WorkspaceViewInput, derive_workspace_view, effective_group_by_for,
    grouping_enabled_for, is_list_only, should_reset_active_tab_for,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarMenu {
    Group,
    Sort,
}

impl RelayApp {
    pub fn active_tab(&self) -> TabId {
        self.active_tab
    }

    pub fn sort_by(&self) -> SortKey {
        self.sort_by
    }

    pub fn completed_sort_by(&self) -> SortKey {
        self.completed_sort_by
    }

    pub fn group_by(&self) -> GroupBy {
        self.group_by
    }

    pub fn view_mode(&self) -> ViewMode {
        self.view_mode
    }

    pub fn toolbar_menu(&self) -> Option<ToolbarMenu> {
        self.toolbar_menu
    }

    pub fn is_group_collapsed(&self, group_id: &str) -> bool {
        self.collapsed_groups.contains(group_id)
    }

    pub fn workspace_view(&self) -> WorkspaceView<'_> {
        derive_workspace_view(&WorkspaceViewInput {
            data: &self.data,
            active_nav: self.active_nav,
            active_list_id: self.active_list_id.as_deref(),
            active_tab: self.active_tab,
            sort_by: self.sort_by,
            group_by: self.group_by,
            completed_sort_by: self.completed_sort_by,
            view_mode: self.view_mode,
            today: &self.today,
            locale: self.settings.locale,
            date_order: Some(self.settings.date_format),
        })
    }

    pub(super) fn select_tab(&mut self, tab: TabId) {
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.clear_batch_selection();
        self.prepare_task_switch();
        self.task_sheet_open = false;
        self.active_tab = tab;
        self.toolbar_menu = None;
        let keep_open = self.inspector_open();
        let view = self.workspace_view();
        self.selected_task_id = keep_open
            .then(|| {
                first_tab_candidate_task(&view, view.visible_tab, view.active_sort_by)
                    .map(|task| task.id.clone())
            })
            .flatten();
    }

    pub(super) fn toggle_toolbar_menu(&mut self, menu: ToolbarMenu) {
        if self.toolbar_menu == Some(menu) {
            self.toolbar_menu = None;
        } else {
            self.list_menu_open = None;
            self.toolbar_menu = Some(menu);
        }
    }

    pub(super) fn close_toolbar_menu(&mut self) {
        self.toolbar_menu = None;
    }

    pub(super) fn select_group_by(&mut self, group_by: GroupBy) {
        self.cancel_board_drag();
        self.group_by = group_by;
        self.toolbar_menu = None;
        self.clear_batch_selection();
    }

    pub(super) fn select_view_mode(&mut self, mode: ViewMode) {
        if is_list_only(self.active_nav, self.active_list_id.as_deref()) && mode != ViewMode::List {
            return;
        }
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_unscheduled_open = false;
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.view_mode = mode;
        self.clear_batch_selection();
    }

    pub(super) fn select_sort(&mut self, next: SortKey) {
        self.toolbar_menu = None;
        self.clear_batch_selection();
        if self.active_list_id.is_none() && self.active_nav == NavId::Completed {
            self.completed_sort_by = next;
            return;
        }
        self.sort_by = next;
        if next != SortKey::Due {
            let list_id = self.active_list_id.as_deref();
            let grouping_enabled = grouping_enabled_for(self.active_nav, list_id);
            let effective_group_by =
                effective_group_by_for(self.active_nav, list_id, self.group_by);
            if grouping_enabled && effective_group_by == GroupBy::Time {
                self.group_by = GroupBy::None;
            }
        }
    }

    pub(super) fn toggle_group_collapsed(&mut self, group_id: &str) {
        let was_expanded = !self.collapsed_groups.contains(group_id);
        let expanded = !was_expanded;
        if expanded {
            self.collapsed_groups.remove(group_id);
        } else {
            self.collapsed_groups.insert(group_id.to_owned());
        }
        let now = self.boot_config.clock.now_instant();
        self.animations
            .set_group_reveal(group_id, was_expanded, expanded, now);
    }

    pub(super) fn select_task(&mut self, task_id: &str) {
        if !self.data.tasks.iter().any(|task| task.id == task_id) {
            return;
        }
        if self.keyboard_modifiers.control() || self.keyboard_modifiers.command() {
            self.batch_toggle_task(task_id);
            return;
        }
        if self.keyboard_modifiers.shift() && self.batch.anchor.is_some() {
            self.batch_select_range(task_id);
            return;
        }
        self.clear_batch_selection();
        self.batch.anchor = Some(task_id.to_owned());
        self.toolbar_menu = None;
        self.inspector.menu_open = false;
        self.inspector_closing = false;
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.cancel_calendar_drag();
        if self.selected_task_id.as_deref() == Some(task_id) {
            self.commit_inspector_edits();
            if !crate::logic::layout::inspector_docked(self.tier()) {
                self.task_sheet_open = true;
            }
            return;
        }
        self.prepare_task_switch();
        self.selected_task_id = Some(task_id.to_owned());
        self.task_sheet_open = !crate::logic::layout::inspector_docked(self.tier());
    }

    pub(super) fn normalize_active_tab(&mut self) {
        if should_reset_active_tab_for(
            self.active_nav,
            self.active_list_id.as_deref(),
            self.active_tab,
            &self.data.tasks,
            &self.today,
        ) {
            self.active_tab = TabId::All;
        }
    }
}
