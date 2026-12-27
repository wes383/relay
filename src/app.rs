//! Workspace application state and message routing.

mod accessors;
mod animation;
mod batch;
#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod batch_undo_tests;
mod board;
mod cache;
mod calendar;
#[cfg(test)]
mod calendar_sheet_tests;
mod command_palette;
mod config;
mod content;
mod context_menu;
mod context_menu_rows;
#[cfg(test)]
mod context_menu_tests;
mod description_edit;
mod drag_session;
mod focus;
mod frames;
mod gate;
#[cfg(test)]
mod group_reveal_tests;
mod inspector;
mod inspector_props;
mod inspector_state;
mod keyboard;
mod list_drag;
mod menu_items;
mod menu_rows;
mod menu_scope;
mod message;
mod mobile_nav;
#[cfg(test)]
mod navigation_tests;
mod overlay;
mod persistence;
mod platform;
#[cfg(test)]
mod platform_tests;
mod quick_add;
mod quick_capture;
#[cfg(test)]
mod quick_capture_tests;
mod recovery;
#[cfg(test)]
mod reminder_tests;
#[cfg(test)]
mod reminder_ui_tests;
mod reminders;
mod resize;
pub mod screenshot;
mod settings;
mod shortcuts;
mod sidebar;
mod task_dialog;
mod time_picker;
mod toast;
mod today;
mod transfer;
#[cfg(test)]
mod transfer_tests;
mod update;
mod window_chrome;

use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Duration;

use iced::theme::Mode;

use self::animation::AnimationState;
use self::board::BoardDrag;
use self::calendar::CalendarDrag;
use self::inspector::InspectorState;
use self::list_drag::ListDrag;
use self::resize::ResizeDrag;
use self::toast::ToastQueue;
use self::window_chrome::WindowChromeState;
use crate::logic::calendar::CalendarMode;
use crate::logic::navigation_history::NavigationHistory;
use crate::logic::persistence::SaveCoordinator;
use crate::logic::startup::LastVisitedView;
use crate::logic::workspace_data::{AppData, GroupBy, NavId, SortKey, TabId, ViewMode};
use crate::storage::{UserSettings, WorkspaceLayout};

pub use self::animation::OverlayMotion;
pub(crate) use self::calendar::CALENDAR_TIMELINE_ID;
pub use self::calendar::CalendarHoverRegion;
pub use self::command_palette::{
    CommandPaletteState, command_palette_input_id, command_palette_list_id,
};
pub use self::config::BootConfig;
pub use self::content::ToolbarMenu;
pub use self::context_menu::{
    ContextMenuAction, ContextMenuState, ContextMenuTarget, ContextSubmenuKind,
};
pub use self::inspector::{
    INSPECTOR_DESCRIPTION_ID, INSPECTOR_SUBTASK_INPUT_ID, INSPECTOR_TITLE_INPUT_ID,
    InspectorPopover, InspectorState as InspectorUiState, RecurrenceDraft,
    inspector_description_id, inspector_subtask_input_id, inspector_title_input_id,
};
use self::keyboard::MenuNavState;
pub use self::keyboard::SidebarFocusTarget;
pub use self::menu_scope::MenuScope;
pub use self::message::Message;
pub use self::quick_add::{QUICK_ADD_INPUT_ID, QuickAddState, quick_add_input_id};
pub use self::quick_capture::{
    QUICK_CAPTURE_INPUT_ID, QUICK_CAPTURE_SHADOW_MARGIN, quick_capture_input_id,
};
pub use self::recovery::RecoveryState;
pub use self::settings::SettingsMenu;
pub use self::sidebar::{LIST_NAME_INPUT_ID, ListDialogMode, ListDialogState};
pub use self::task_dialog::{
    TASK_DIALOG_TITLE_ID, TaskDialogDropdown, TaskDialogMode, TaskDialogState,
    task_dialog_description_id, task_dialog_title_id,
};

pub use crate::logic::clock::Clock;

pub struct RelayApp {
    pub data: AppData,
    pub(crate) data_epoch: u64,
    pub(crate) sidebar_counts_cache: RefCell<cache::SidebarCountsCache>,
    selected_task_index_cache: RefCell<cache::SelectedTaskIndexCache>,
    pub settings: UserSettings,
    pub layout: WorkspaceLayout,
    pub(crate) last_visited: LastVisitedView,
    pub(crate) navigation_history: NavigationHistory,
    pub today: String,
    midnight_delay: Duration,
    pub system_mode: Mode,
    window_width: f32,
    window_height: f32,
    animations: AnimationState,
    active_nav: NavId,
    active_list_id: Option<String>,
    active_tab: TabId,
    sort_by: SortKey,
    group_by: GroupBy,
    completed_sort_by: SortKey,
    view_mode: ViewMode,
    toolbar_menu: Option<ToolbarMenu>,
    collapsed_groups: HashSet<String>,
    selected_task_id: Option<String>,
    pub calendar_anchor: String,
    pub calendar_mode: CalendarMode,
    calendar_day: Option<String>,
    calendar_unscheduled_open: bool,
    calendar_hovered_task: Option<String>,
    pub calendar_now_minutes: i32,
    calendar_drag: Option<CalendarDrag>,
    settings_open: bool,
    settings_menu: Option<SettingsMenu>,
    mobile_nav_open: bool,
    task_sheet_open: bool,
    inspector_closing: bool,
    inspector: InspectorState,
    sidebar_hovered: bool,
    sidebar_hovered_list: Option<String>,
    lists_collapsed: bool,
    resize_drag: Option<ResizeDrag>,
    board_drag: Option<BoardDrag>,
    list_drag: Option<ListDrag>,
    ime_state: crate::logic::ime::ImeState,
    menu_nav: MenuNavState,
    keyboard_modality: bool,
    sidebar_focus: Option<SidebarFocusTarget>,
    list_dialog: Option<ListDialogState>,
    list_menu_open: Option<String>,
    pending_confirm_delete_list: bool,
    pending_confirm_delete_task: bool,
    pending_delete_list: Option<String>,
    task_dialog: Option<TaskDialogState>,
    pending_delete_task: Option<String>,
    command_palette: Option<CommandPaletteState>,
    quick_add: Option<QuickAddState>,
    context_menu: Option<ContextMenuState>,
    toasts: ToastQueue,
    pub(crate) boot_config: BootConfig,
    pub(crate) bootstrapped: bool,
    pub(crate) autosave_allowed: bool,
    pub(crate) storage_unavailable: bool,
    pub(crate) persistence: SaveCoordinator,
    pub(crate) recovery: Option<RecoveryState>,
    pub(crate) close_flush_failed: Option<String>,
    /// Data epoch of the last due-reminder scan (`u64::MAX` forces one on boot).
    pub(crate) last_reminder_scan_epoch: u64,
    pub(crate) exit_requested: bool,
    pub(crate) window_chrome: WindowChromeState,
    pub(crate) platform: platform::PlatformState,
    pub(crate) quick_capture: quick_capture::QuickCaptureState,
    pub(crate) transfer: transfer::TransferState,
    pub(crate) batch: batch::BatchState,
    pub(crate) keyboard_modifiers: iced::keyboard::Modifiers,
}
