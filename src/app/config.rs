//! Boot configuration for injecting storage, clock, date, and initial state.

use std::path::PathBuf;
use std::time::Duration;

use iced::theme::Mode;
use iced::{Task, system};

use super::animation::AnimationState;
use super::{Message, RelayApp};
use crate::logic::clock::Clock;
use crate::logic::workspace_data::{milliseconds_until_next_midnight, today_key};
use crate::storage::{StoredState, UserSettings, WorkspaceLayout, state_file_path};

/// Dependencies and initial data for `RelayApp` bootstrap.
///
/// The default reproduces the production desktop app. Tests and deterministic
/// screenshot tooling override `clock`, `fixed_today`, `settings_override`,
/// `storage_path`, `system_mode`, or `persist`.
#[derive(Debug, Clone)]
pub struct BootConfig {
    /// Target `state.json` path; `None` disables disk persistence.
    pub storage_path: Option<PathBuf>,
    /// Overrides the current local date (`YYYY-MM-DD`).
    pub fixed_today: Option<String>,
    /// Wall and monotonic clock used for domain timestamps and save deadlines.
    pub clock: Clock,
    /// Initial settings used when no saved file exists; also controls locale.
    pub settings_override: Option<UserSettings>,
    /// When `Some`, skips the initial disk read and applies this state directly.
    pub initial_state: Option<StoredState>,
    /// Whether disk autosave is enabled (`false` = pure in-memory workspace).
    pub persist: bool,
    /// Initial window size in logical pixels.
    pub window_size: (f32, f32),
    /// Pinned initial OS theme mode (`None` follows the OS and refreshes async).
    pub system_mode: Option<Mode>,
    /// Enables real OS integration (tray icon, global hotkey, Run-key state).
    /// Off by default so tests, the gallery, and the screenshot harness never
    /// touch the system tray or registry.
    pub system_integration: bool,
    /// Opens the main workspace window during boot (production daemon boot).
    /// Off for tests, the screenshot harness, and embedded use.
    pub open_main_window: bool,
}

impl Default for BootConfig {
    fn default() -> Self {
        Self {
            storage_path: state_file_path(),
            fixed_today: None,
            clock: Clock::default(),
            settings_override: None,
            initial_state: None,
            persist: true,
            window_size: (1280.0, 720.0),
            system_mode: None,
            system_integration: false,
            open_main_window: false,
        }
    }
}

impl RelayApp {
    pub fn boot() -> (Self, Task<Message>) {
        Self::boot_with(BootConfig {
            system_integration: true,
            open_main_window: true,
            ..BootConfig::default()
        })
    }

    pub fn boot_with(mut config: BootConfig) -> (Self, Task<Message>) {
        let clock = config.clock;
        let now_ms = clock.now_millis();
        let today = config.fixed_today.clone().unwrap_or_else(today_key);
        let fallback_settings = config.settings_override.take().unwrap_or_else(|| {
            let locale: Option<String> = sys_locale::get_locale();
            let languages: Vec<String> = locale.into_iter().collect();
            UserSettings::detect_from_languages(&languages)
        });
        let fallback_for_load = fallback_settings.clone();
        let midnight_delay = Duration::from_millis(milliseconds_until_next_midnight(now_ms));
        let window_width = config.window_size.0.max(1.0);
        let window_height = config.window_size.1.max(1.0);

        let layout: WorkspaceLayout = config
            .initial_state
            .as_ref()
            .map(|state| state.layout)
            .unwrap_or_default();
        // `handle_initial_state_loaded` applies the injected state right after
        // construction, so start from empty defaults instead of cloning its data.
        let data = if config.initial_state.is_some() {
            crate::logic::workspace_data::AppData::default()
        } else {
            crate::logic::workspace_data::create_initial_data_with_clock(
                &today,
                fallback_settings.locale,
                now_ms,
            )
        };
        let selected_task_id = data.tasks.first().map(|task| task.id.clone());
        let initial_system_mode = config
            .system_mode
            .unwrap_or_else(crate::theme::initial_system_mode);

        let theme_task: Task<Message> = if config.system_mode.is_some() {
            Task::none()
        } else {
            system::theme().map(Message::SystemTheme)
        };

        let initial_state = config.initial_state.take();
        let persist = config.persist;
        let mut app = Self {
            data,
            data_epoch: 0,
            sidebar_counts_cache: Default::default(),
            selected_task_index_cache: Default::default(),
            settings: fallback_settings.clone(),
            layout,
            last_visited: crate::logic::startup::LastVisitedView::default(),
            navigation_history: crate::logic::navigation_history::NavigationHistory::new(
                crate::logic::navigation_history::ViewDestination::all(),
            ),
            today: today.clone(),
            midnight_delay,
            system_mode: initial_system_mode,
            window_width,
            window_height,
            animations: AnimationState::new(!layout.sidebar_collapsed, false),
            active_nav: crate::logic::workspace_data::NavId::MyTasks,
            active_list_id: None,
            active_tab: crate::logic::workspace_data::TabId::All,
            sort_by: crate::logic::workspace_data::SortKey::Due,
            group_by: crate::logic::workspace_data::GroupBy::Time,
            completed_sort_by: crate::logic::workspace_data::SortKey::Completed,
            view_mode: crate::logic::workspace_data::ViewMode::List,
            toolbar_menu: None,
            collapsed_groups: Default::default(),
            selected_task_id,
            calendar_anchor: today,
            calendar_mode: crate::logic::calendar::CalendarMode::Month,
            calendar_day: None,
            calendar_unscheduled_open: false,
            calendar_hovered_task: None,
            calendar_now_minutes: 0,
            calendar_drag: None,
            settings_open: false,
            settings_menu: None,
            mobile_nav_open: false,
            task_sheet_open: false,
            inspector_closing: false,
            inspector: Default::default(),
            sidebar_hovered: false,
            sidebar_hovered_list: None,
            lists_collapsed: false,
            resize_drag: None,
            board_drag: None,
            list_drag: None,
            ime_state: Default::default(),
            menu_nav: Default::default(),
            keyboard_modality: false,
            sidebar_focus: None,
            list_dialog: None,
            list_menu_open: None,
            pending_confirm_delete_list: false,
            pending_confirm_delete_task: false,
            pending_delete_list: None,
            task_dialog: None,
            pending_delete_task: None,
            command_palette: None,
            quick_add: None,
            context_menu: None,
            toasts: Default::default(),
            boot_config: config,
            bootstrapped: false,
            autosave_allowed: false,
            storage_unavailable: false,
            persistence: Default::default(),
            recovery: None,
            close_flush_failed: None,
            last_reminder_scan_epoch: u64::MAX,
            exit_requested: false,
            window_chrome: Default::default(),
            platform: Default::default(),
            quick_capture: Default::default(),
            transfer: Default::default(),
            batch: Default::default(),
            keyboard_modifiers: Default::default(),
        };

        if let Some(state) = initial_state {
            app.handle_initial_state_loaded(crate::storage::LoadOutcome {
                state,
                status: crate::storage::LoadStatus::Ready { seeded: false },
                backup_state: None,
                needs_writeback: false,
            });
            app.init_platform();
            let open_task = app.main_window_open_task();
            return (app, Task::batch([open_task, theme_task]));
        }

        if !persist {
            app.handle_initial_state_loaded(crate::storage::LoadOutcome {
                state: StoredState::fresh_with_clock(&app.today, fallback_settings.clone(), now_ms),
                status: crate::storage::LoadStatus::Ready { seeded: true },
                backup_state: None,
                needs_writeback: false,
            });
            app.init_platform();
            let open_task = app.main_window_open_task();
            return (app, Task::batch([open_task, theme_task]));
        }

        if app.boot_config.storage_path.is_none() {
            app.storage_unavailable = true;
        }
        let load_task = Self::load_state_task(
            app.boot_config.storage_path.clone(),
            app.today.clone(),
            fallback_for_load,
            now_ms,
        );
        app.init_platform();
        let open_task = app.main_window_open_task();
        (app, Task::batch([load_task, theme_task, open_task]))
    }

    /// Opens the undecorated main window when running under the multi-window
    /// daemon (production boot only).
    fn main_window_open_task(&mut self) -> Task<Message> {
        if !self.boot_config.open_main_window {
            return Task::none();
        }
        let (id, open_task) = iced::window::open(main_window_settings());
        self.window_chrome.window_id = Some(id);
        let query = self.query_window_maximized();
        open_task
            .map(move |_| Message::MainWindowIdObserved(id))
            .chain(query)
    }
}

fn main_window_settings() -> iced::window::Settings {
    iced::window::Settings {
        size: RelayApp::window_size(),
        position: iced::window::Position::Centered,
        decorations: false,
        icon: crate::theme::window_icon(),
        min_size: Some(iced::Size::new(crate::logic::layout::CARD_MIN_WIDTH, 480.0)),
        platform_specific: iced::window::settings::PlatformSpecific {
            undecorated_shadow: true,
            ..iced::window::settings::PlatformSpecific::default()
        },
        // Close requests are handled by `ClosePhase` / close-to-tray instead
        // of letting winit destroy the window immediately.
        exit_on_close_request: false,
        ..iced::window::Settings::default()
    }
}
