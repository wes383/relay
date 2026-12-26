//! Persistence scheduling, recovery application, and close-time safe flush.

use std::path::{Path, PathBuf};

use iced::Task;

use super::animation::AnimationState;
use super::inspector::InspectorState;
use super::toast::ToastQueue;
use super::{Message, RelayApp};
use crate::logic::calendar::CalendarMode;
use crate::logic::persistence::{ClosePhase, SaveCompleted, SaveCoordinator, SaveTick};
use crate::logic::workspace_data::{TabId, today_key};
use crate::storage::{self, StoredState};

impl RelayApp {
    /// Marks the current snapshot dirty so the debounce scheduler writes it.
    ///
    /// Central gate: never schedules a write before bootstrap finishes, while
    /// the load-failure recovery page is active, when disk persistence is
    /// unavailable, or after the user chose to discard changes on exit.
    pub fn mark_dirty(&mut self) {
        self.data_epoch = self.data_epoch.wrapping_add(1);
        if self.autosave_allowed && self.bootstrapped {
            self.persistence
                .mark_dirty(self.boot_config.clock.now_instant());
        }
    }

    pub fn snapshot(&self) -> StoredState {
        StoredState::new(
            self.data.clone(),
            self.settings.clone(),
            self.layout,
            self.last_visited.clone(),
        )
    }

    pub fn storage_path(&self) -> Option<&Path> {
        self.boot_config.storage_path.as_deref()
    }

    pub fn is_bootstrapped(&self) -> bool {
        self.bootstrapped
    }

    pub fn autosave_allowed(&self) -> bool {
        self.autosave_allowed
    }

    pub fn storage_unavailable(&self) -> bool {
        self.storage_unavailable
    }

    pub fn save_error(&self) -> Option<&str> {
        self.persistence.last_error()
    }

    pub fn save_in_flight(&self) -> Option<u64> {
        self.persistence.in_flight()
    }

    pub fn close_flush_failed(&self) -> Option<&str> {
        self.close_flush_failed.as_deref()
    }

    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    fn request_exit(&mut self) -> Task<Message> {
        self.exit_requested = true;
        iced::exit()
    }

    pub(crate) fn load_state_task(
        path: Option<PathBuf>,
        today: String,
        fallback_settings: crate::storage::UserSettings,
        now_ms: i64,
    ) -> Task<Message> {
        Task::perform(
            async move { storage::load_state(path.as_deref(), &today, fallback_settings, now_ms) },
            |outcome| Message::InitialStateLoaded(Box::new(outcome)),
        )
    }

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

        let sidebar_open = !self.layout.sidebar_collapsed;
        let inspector_open = self.inspector_open();
        self.animations = AnimationState::new(sidebar_open, inspector_open);
        self.toasts = ToastQueue::default();

        self.persistence = SaveCoordinator::default();
        self.close_flush_failed = None;
    }

    pub(super) fn handle_frame_tick(&mut self) -> Task<Message> {
        self.toasts.prune();
        if !self.autosave_allowed || self.recovery.is_some() {
            return Task::none();
        }
        let tick = self.persistence.poll(self.boot_config.clock.now_instant());
        self.apply_save_tick(tick)
    }

    pub(super) fn retry_save_now(&mut self) -> Task<Message> {
        if !self.autosave_allowed || self.recovery.is_some() {
            return Task::none();
        }
        let tick = self
            .persistence
            .retry_now(self.boot_config.clock.now_instant());
        self.apply_save_tick(tick)
    }

    fn apply_save_tick(&mut self, tick: SaveTick) -> Task<Message> {
        match tick {
            SaveTick::None => Task::none(),
            SaveTick::ExitNow => self.request_exit(),
            SaveTick::Start(seq) => self.save_task(seq),
        }
    }

    pub(super) fn save_task(&self, seq: u64) -> Task<Message> {
        let Some(path) = self.boot_config.storage_path.clone() else {
            let message = crate::strings::messages(self.settings.locale)
                .storage
                .storage_path_unavailable;
            return Task::done(Err(message.to_owned()))
                .map(move |error| Message::PersistFinished(seq, error));
        };
        // Serialize from borrowed state so autosave never deep-clones `AppData`;
        // only the blocking disk write runs off the UI thread.
        let bytes = match storage::encode_state(
            &self.data,
            &self.settings,
            self.layout,
            &self.last_visited,
        ) {
            Ok(bytes) => bytes,
            Err(error) => {
                return Task::done(Err(error.to_string()))
                    .map(move |error| Message::PersistFinished(seq, error));
            }
        };
        Task::perform(
            async move { storage::save_state_bytes(&path, &bytes).map_err(|error| error.to_string()) },
            move |result| Message::PersistFinished(seq, result),
        )
    }

    pub(super) fn handle_persist_finished(
        &mut self,
        seq: u64,
        result: Result<(), String>,
    ) -> Task<Message> {
        let completed =
            self.persistence
                .complete(seq, result, self.boot_config.clock.now_instant());
        match completed {
            SaveCompleted::Ignored | SaveCompleted::Idle | SaveCompleted::RetryScheduled => {
                Task::none()
            }
            SaveCompleted::Next(next_seq) => self.save_task(next_seq),
            SaveCompleted::ExitNow => self.request_exit(),
            SaveCompleted::CloseFailed => {
                self.close_flush_failed = Some(
                    self.persistence
                        .last_error()
                        .unwrap_or(
                            crate::strings::messages(self.settings.locale)
                                .storage
                                .save_failed_banner,
                        )
                        .to_owned(),
                );
                Task::none()
            }
        }
    }

    /// Close requests flush asynchronously off the UI thread. Only clean state
    /// or a completed close flush exits immediately; failed close flushes keep
    /// the window open and offer retry / cancel / discard choices.
    pub(super) fn handle_close_requested(&mut self) -> Task<Message> {
        if !self.bootstrapped {
            return self.request_exit();
        }
        if self.close_flush_failed.is_some()
            || self.persistence.close_phase() == ClosePhase::Waiting
        {
            return Task::none();
        }
        if !self.autosave_allowed || self.recovery.is_some() {
            return self.request_exit();
        }
        let tick = self
            .persistence
            .request_close(self.boot_config.clock.now_instant());
        self.apply_save_tick(tick)
    }

    pub(super) fn retry_close_save(&mut self) -> Task<Message> {
        self.cancel_close_save();
        self.handle_close_requested()
    }

    pub(super) fn cancel_close_save(&mut self) {
        self.close_flush_failed = None;
        self.persistence.cancel_close();
    }

    pub(super) fn discard_and_exit(&mut self) -> Task<Message> {
        self.autosave_allowed = false;
        self.close_flush_failed = None;
        self.persistence.cancel_close();
        self.request_exit()
    }
}
