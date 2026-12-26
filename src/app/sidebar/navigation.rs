use crate::app::RelayApp;
use crate::logic::layout::{self, ResizeTarget};
use crate::logic::navigation_history::ViewDestination;
use crate::logic::startup::LastVisitedView;
use crate::logic::workspace_data::{NavId, TabId};
use crate::logic::workspace_view::{get_list_candidate_tasks, get_nav_candidate_tasks};

impl RelayApp {
    pub(in crate::app) fn first_view_candidate_id(&self) -> Option<String> {
        if let Some(list_id) = self.active_list_id.as_deref() {
            get_list_candidate_tasks(&self.data, list_id, self.sort_by)
                .first()
                .map(|task| task.id.clone())
        } else {
            get_nav_candidate_tasks(
                &self.data,
                self.active_nav,
                &self.today,
                self.sort_by,
                self.completed_sort_by,
            )
            .first()
            .map(|task| task.id.clone())
        }
    }

    pub(in crate::app) fn select_nav(&mut self, nav: NavId) {
        self.apply_navigation(ViewDestination { nav, list_id: None }, true);
    }

    pub(in crate::app) fn select_list(&mut self, list_id: &str) {
        if !self.data.lists.iter().any(|list| list.id == list_id) {
            return;
        }
        self.apply_navigation(
            ViewDestination {
                nav: NavId::MyTasks,
                list_id: Some(list_id.to_owned()),
            },
            true,
        );
    }

    fn apply_navigation(&mut self, destination: ViewDestination, record_history: bool) {
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.clear_batch_selection();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.prepare_task_switch();
        self.task_sheet_open = false;
        self.mobile_nav_open = false;
        self.list_menu_open = None;
        self.toolbar_menu = None;
        self.settings_open = false;
        self.settings_menu = None;
        self.close_context_menu();
        let keep_open = self.inspector_open();
        self.active_nav = destination.nav;
        self.active_list_id = destination.list_id;
        self.active_tab = TabId::All;
        if record_history {
            self.navigation_history.push(self.current_destination());
        }
        self.remember_last_visited();
        let candidate = keep_open.then(|| self.first_view_candidate_id()).flatten();
        self.selected_task_id = candidate;
    }

    pub(in crate::app) fn current_destination(&self) -> ViewDestination {
        ViewDestination {
            nav: self.active_nav,
            list_id: self.active_list_id.clone(),
        }
    }

    /// Records the current destination at the end of a programmatic navigation
    /// that changed `active_nav` / `active_list_id` directly.
    pub(in crate::app) fn record_navigation(&mut self) {
        self.navigation_history.push(self.current_destination());
        self.remember_last_visited();
    }

    fn history_navigation_blocked(&self) -> bool {
        // Transient menus and popovers intentionally do not block history:
        // flipping the title-bar buttons into their disabled style whenever a
        // context menu opened/closed made the left icons visibly flash.
        !self.bootstrapped
            || self.recovery.is_some()
            || self.close_flush_failed.is_some()
            || self.any_drag_session_active()
            || self.task_dialog.is_some()
            || self.pending_delete_task.is_some()
            || self.list_dialog.is_some()
            || self.pending_delete_list.is_some()
            || self.command_palette.is_some()
            || self.quick_add.is_some()
    }

    pub fn can_navigate_back(&self) -> bool {
        !self.history_navigation_blocked() && self.navigation_history.can_back()
    }

    pub fn can_navigate_forward(&self) -> bool {
        !self.history_navigation_blocked() && self.navigation_history.can_forward()
    }

    pub(in crate::app) fn navigate_back(&mut self) -> bool {
        self.navigate_history(false)
    }

    pub(in crate::app) fn navigate_forward(&mut self) -> bool {
        self.navigate_history(true)
    }

    fn navigate_history(&mut self, forward: bool) -> bool {
        if self.history_navigation_blocked() {
            return false;
        }
        let destination = if forward {
            self.navigation_history.forward()
        } else {
            self.navigation_history.back()
        };
        let Some(destination) = destination else {
            return false;
        };
        if !destination.is_valid(&self.data.lists) {
            if let Some(list_id) = destination.list_id.as_deref() {
                self.navigation_history.remove_list(list_id);
            }
            self.navigation_history.reset(self.current_destination());
            return false;
        }
        self.apply_navigation(destination, false);
        true
    }

    fn remember_last_visited(&mut self) {
        let next = match &self.active_list_id {
            Some(list_id) => LastVisitedView {
                nav: NavId::MyTasks,
                list_id: Some(list_id.clone()),
            },
            None => LastVisitedView {
                nav: self.active_nav,
                list_id: None,
            },
        };
        if self.last_visited != next {
            self.last_visited = next;
            self.mark_dirty();
        }
    }

    pub(in crate::app) fn toggle_lists_collapsed(&mut self) {
        self.lists_collapsed = !self.lists_collapsed;
        self.list_menu_open = None;
    }

    pub(in crate::app) fn toggle_sidebar(&mut self) {
        if !layout::sidebar_visible(self.tier()) {
            return;
        }
        if self
            .resize_drag
            .is_some_and(|drag| drag.target == ResizeTarget::Sidebar)
        {
            self.cancel_resize();
        }
        self.layout.sidebar_collapsed = !self.layout.sidebar_collapsed;
        self.sidebar_hovered_list = None;
        self.list_menu_open = None;
        self.toolbar_menu = None;
        self.mark_dirty();
    }

    pub(in crate::app) fn update_sidebar_list_hover(&mut self, list_id: &str, hovered: bool) {
        if hovered {
            if self.sidebar_hovered_list.as_deref() != Some(list_id) {
                self.sidebar_hovered_list = Some(list_id.to_owned());
            }
        } else if self.sidebar_hovered_list.as_deref() == Some(list_id) {
            self.sidebar_hovered_list = None;
        }
    }
}
