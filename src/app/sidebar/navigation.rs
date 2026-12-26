use crate::app::RelayApp;
use crate::logic::layout::{self, ResizeTarget};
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
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.prepare_task_switch();
        self.task_sheet_open = false;
        self.mobile_nav_open = false;
        self.list_menu_open = None;
        self.toolbar_menu = None;
        self.settings_open = false;
        self.settings_menu = None;
        let keep_open = self.inspector_open();
        self.active_nav = nav;
        self.active_list_id = None;
        self.active_tab = TabId::All;
        self.remember_last_visited();
        let candidate = keep_open
            .then(|| {
                get_nav_candidate_tasks(
                    &self.data,
                    nav,
                    &self.today,
                    self.sort_by,
                    self.completed_sort_by,
                )
                .first()
                .map(|task| task.id.clone())
            })
            .flatten();
        self.selected_task_id = candidate;
    }

    pub(in crate::app) fn select_list(&mut self, list_id: &str) {
        if !self.data.lists.iter().any(|list| list.id == list_id) {
            return;
        }
        self.cancel_board_drag();
        self.cancel_calendar_drag();
        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.prepare_task_switch();
        self.task_sheet_open = false;
        self.mobile_nav_open = false;
        self.list_menu_open = None;
        self.toolbar_menu = None;
        self.settings_open = false;
        self.settings_menu = None;
        let keep_open = self.inspector_open();
        self.active_nav = NavId::MyTasks;
        self.active_list_id = Some(list_id.to_owned());
        self.active_tab = TabId::All;
        self.remember_last_visited();
        let candidate = keep_open
            .then(|| {
                get_list_candidate_tasks(&self.data, list_id, self.sort_by)
                    .first()
                    .map(|task| task.id.clone())
            })
            .flatten();
        self.selected_task_id = candidate;
    }

    pub(in crate::app) fn remember_last_visited(&mut self) {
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
