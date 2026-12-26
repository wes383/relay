//! Snapshot application shared by initial load, recovery restore, and import replace.

use super::*;
use crate::logic::calendar::CalendarMode;
use crate::logic::workspace_data::TabId;

impl RelayApp {
    /// Applies a freshly loaded or explicitly restored snapshot and resets UI
    /// overlay/animation state that may belong to a previous dataset.
    pub(crate) fn apply_loaded_snapshot(&mut self, state: StoredState) {
        let StoredState {
            data,
            settings,
            layout,
            last_visited,
            ..
        } = state;
        self.data = data;
        self.data_epoch = self.data_epoch.wrapping_add(1);
        self.settings = settings;
        self.layout = layout;
        self.today = self
            .boot_config
            .fixed_today
            .clone()
            .unwrap_or_else(today_key);
        self.calendar_anchor = self.today.clone();

        let destination = crate::logic::startup::resolve_startup_view(
            self.settings.startup_view,
            self.settings.startup_list_id.as_deref(),
            &last_visited,
            &self.data.lists,
        );
        self.navigation_history
            .reset(crate::logic::navigation_history::ViewDestination {
                nav: destination.nav,
                list_id: destination.list_id.clone(),
            });
        self.active_nav = destination.nav;
        self.active_list_id = destination.list_id;
        self.active_tab = TabId::All;
        self.view_mode = self.settings.default_view_mode;
        self.last_visited = last_visited;
        self.selected_task_id = self.first_view_candidate_id();
        self.collapsed_groups.clear();
        self.animations.clear_group_reveals();
        self.toolbar_menu = None;
        self.context_menu = None;
        self.command_palette = None;

        self.inspector = InspectorState::default();
        self.inspector_closing = false;
        self.task_sheet_open = false;
        self.settings_open = false;
        self.settings_menu = None;
        self.mobile_nav_open = false;
        self.sidebar_hovered = false;
        self.sidebar_hovered_list = None;
        self.list_dialog = None;
        self.list_menu_open = None;
        self.pending_confirm_delete_list = false;
        self.pending_confirm_delete_task = false;
        self.pending_delete_list = None;
        self.task_dialog = None;
        self.pending_delete_task = None;

        self.calendar_day = None;
        self.calendar_unscheduled_open = false;
        self.calendar_hovered_task = None;
        self.calendar_mode = CalendarMode::Month;
        self.calendar_now_minutes = self.minutes_now();

        self.resize_drag = None;
        self.board_drag = None;
        self.calendar_drag = None;
        self.list_drag = None;
        self.batch = Default::default();
        self.transfer = Default::default();
        self.platform.return_to_tray = false;
        self.sync_platform_settings();

        let sidebar_open = !self.layout.sidebar_collapsed;
        let inspector_open = self.inspector_open();
        self.animations = AnimationState::new(sidebar_open, inspector_open);
        self.toasts = ToastQueue::default();

        self.persistence = SaveCoordinator::default();
        self.close_flush_failed = None;
    }
}
