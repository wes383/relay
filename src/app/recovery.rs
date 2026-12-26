//! Load-failure recovery state and recovery action handlers.

use std::path::PathBuf;

use iced::Task;

use super::{Message, RelayApp};
use crate::storage::{self, LoadFailure, LoadOutcome, StoredState};

/// State for the full-screen recovery page shown when the main data file cannot
/// be safely loaded. While this is present, autosave is disabled.
#[derive(Debug)]
pub struct RecoveryState {
    pub failure: LoadFailure,
    pub backup_state: Option<StoredState>,
    pub confirm_fresh: bool,
    pub busy: bool,
    pub action_error: Option<String>,
    pub notice: Option<String>,
}

impl RecoveryState {
    pub fn new(failure: LoadFailure, backup_state: Option<StoredState>) -> Self {
        Self {
            failure,
            backup_state,
            confirm_fresh: false,
            busy: false,
            action_error: None,
            notice: None,
        }
    }
}

impl RelayApp {
    pub fn recovery(&self) -> Option<&RecoveryState> {
        self.recovery.as_ref()
    }

    pub(crate) fn enter_load_recovery(
        &mut self,
        failure: LoadFailure,
        backup: Option<StoredState>,
    ) {
        self.autosave_allowed = false;
        self.storage_unavailable = false;
        self.close_flush_failed = None;
        self.persistence.cancel_close();
        self.recovery = Some(RecoveryState::new(failure, backup));
    }

    pub(crate) fn handle_initial_state_loaded(&mut self, outcome: LoadOutcome) {
        self.bootstrapped = true;
        match outcome.status {
            crate::storage::LoadStatus::LoadFailed(failure) => {
                self.enter_load_recovery(failure, outcome.backup_state);
            }
            crate::storage::LoadStatus::NoPath => {
                self.recovery = None;
                self.apply_loaded_snapshot(outcome.state);
                self.autosave_allowed = false;
                self.storage_unavailable = self.boot_config.persist;
            }
            crate::storage::LoadStatus::Ready { .. } => {
                self.recovery = None;
                self.storage_unavailable = false;
                self.apply_loaded_snapshot(outcome.state);
                self.autosave_allowed =
                    self.boot_config.persist && self.boot_config.storage_path.is_some();
                if outcome.needs_writeback && self.autosave_allowed {
                    self.mark_dirty();
                }
            }
        }
    }

    pub(super) fn recovery_retry_load(&mut self) -> Task<Message> {
        let Some(recovery) = self.recovery.as_mut() else {
            return Task::none();
        };
        if recovery.busy {
            return Task::none();
        }
        recovery.busy = true;
        recovery.action_error = None;
        recovery.notice = None;
        recovery.confirm_fresh = false;
        Self::load_state_task(
            self.boot_config.storage_path.clone(),
            self.today.clone(),
            self.settings.clone(),
            self.boot_config.clock.now_millis(),
        )
    }

    pub(super) fn recovery_restore_backup(&mut self) -> Task<Message> {
        let Some(recovery) = self.recovery.as_mut() else {
            return Task::none();
        };
        if recovery.busy {
            return Task::none();
        }
        let Some(backup) = recovery.backup_state.clone() else {
            return Task::none();
        };
        let Some(path) = self.boot_config.storage_path.clone() else {
            return Task::none();
        };
        recovery.busy = true;
        recovery.action_error = None;
        recovery.notice = None;
        recovery.confirm_fresh = false;
        let today = self.today.clone();
        let now_ms = self.boot_config.clock.now_millis();
        Task::perform(
            async move {
                storage::restore_backup_to_main(&path, &backup, &today, now_ms)
                    .map_err(|error| error.to_string())
            },
            Message::RecoveryBackupRestored,
        )
    }

    pub(super) fn recovery_request_fresh(&mut self) {
        if let Some(recovery) = self.recovery.as_mut()
            && !recovery.busy
        {
            recovery.confirm_fresh = true;
            recovery.action_error = None;
            recovery.notice = None;
        }
    }

    pub(super) fn recovery_cancel_fresh(&mut self) {
        if let Some(recovery) = self.recovery.as_mut() {
            recovery.confirm_fresh = false;
        }
    }

    pub(super) fn recovery_confirm_fresh(&mut self) -> Task<Message> {
        let Some(recovery) = self.recovery.as_mut() else {
            return Task::none();
        };
        if recovery.busy {
            return Task::none();
        }
        let Some(path) = self.boot_config.storage_path.clone() else {
            recovery.action_error = Some(
                crate::strings::messages(self.settings.locale)
                    .storage
                    .storage_path_unavailable
                    .to_owned(),
            );
            recovery.confirm_fresh = false;
            return Task::none();
        };
        recovery.busy = true;
        recovery.action_error = None;
        recovery.notice = None;
        recovery.confirm_fresh = false;
        let today = self.today.clone();
        let settings = self.settings.clone();
        let now_ms = self.boot_config.clock.now_millis();
        Task::perform(
            async move {
                storage::reset_with_fresh_state(&path, &today, settings, now_ms)
                    .map_err(|error| error.to_string())
            },
            Message::RecoveryFreshStarted,
        )
    }

    pub(super) fn recovery_export_raw(&mut self) -> Task<Message> {
        let Some(recovery) = self.recovery.as_mut() else {
            return Task::none();
        };
        if recovery.busy {
            return Task::none();
        }
        let Some(path) = self.boot_config.storage_path.clone() else {
            return Task::none();
        };
        recovery.busy = true;
        recovery.action_error = None;
        recovery.notice = None;
        recovery.confirm_fresh = false;
        let now_ms = self.boot_config.clock.now_millis();
        Task::perform(
            async move { storage::export_raw_state(&path, now_ms).map_err(|error| error.to_string()) },
            Message::RecoveryRawExported,
        )
    }

    pub(super) fn handle_recovery_restored(
        &mut self,
        result: Result<StoredState, String>,
    ) -> Task<Message> {
        match result {
            Ok(state) => {
                self.recovery = None;
                self.storage_unavailable = false;
                self.apply_loaded_snapshot(state);
                self.autosave_allowed =
                    self.boot_config.persist && self.boot_config.storage_path.is_some();
            }
            Err(error) => {
                if let Some(recovery) = self.recovery.as_mut() {
                    recovery.busy = false;
                    recovery.action_error = Some(error);
                }
            }
        }
        Task::none()
    }

    pub(super) fn handle_recovery_raw_exported(&mut self, result: Result<PathBuf, String>) {
        let Some(recovery) = self.recovery.as_mut() else {
            return;
        };
        recovery.busy = false;
        match result {
            Ok(path) => {
                recovery.action_error = None;
                let messages = crate::strings::messages(self.settings.locale);
                recovery.notice = Some((messages.storage.export_saved)(
                    path.to_string_lossy().as_ref(),
                ));
            }
            Err(error) => {
                recovery.action_error = Some(error);
            }
        }
    }
}
