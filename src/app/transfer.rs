//! JSON data export/import orchestration, file dialogs, and merge/replace apply.

use std::path::{Path, PathBuf};

use iced::Task;

use super::animation::OverlayKind;
use super::{Message, RelayApp};
use crate::logic::transfer::{export_file_name, merge_imported_data};
use crate::storage::{self, StoredState};
use crate::strings::messages;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImportChoice {
    Merge,
    Replace,
}

#[derive(Default)]
pub(crate) struct TransferState {
    pub pending_import: Option<StoredState>,
    pub import_choice: Option<ImportChoice>,
}

fn dialog_directory(storage_path: Option<&Path>) -> Option<PathBuf> {
    directories::UserDirs::new()
        .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
        .or_else(|| storage_path.and_then(|path| path.parent().map(Path::to_path_buf)))
}

impl RelayApp {
    pub(crate) fn pending_import(&self) -> Option<&StoredState> {
        self.transfer.pending_import.as_ref()
    }

    pub(super) fn export_requested(&mut self) -> Task<Message> {
        if !self.bootstrapped || self.recovery.is_some() {
            return Task::none();
        }
        let snapshot = self.snapshot();
        let name = export_file_name(self.now_millis());
        let title = messages(self.settings.locale)
            .transfer
            .export_title
            .to_owned();
        let dir = dialog_directory(self.storage_path());
        Task::perform(
            async move {
                let mut dialog = rfd::FileDialog::new()
                    .set_title(title)
                    .add_filter("JSON", &["json"])
                    .set_file_name(&name);
                if let Some(dir) = dir {
                    dialog = dialog.set_directory(dir);
                }
                let Some(path) = dialog.save_file() else {
                    return Ok(None);
                };
                storage::export_state_file(&path, &snapshot)
                    .map(|()| Some(path))
                    .map_err(|error| error.to_string())
            },
            Message::ExportFinished,
        )
    }

    pub(super) fn handle_export_finished(
        &mut self,
        result: Result<Option<PathBuf>, String>,
    ) -> Task<Message> {
        let m = messages(self.settings.locale);
        match result {
            Ok(Some(path)) => {
                self.push_toast(m.toast.exported, Some(path.display().to_string()));
            }
            Ok(None) => {}
            Err(error) => {
                self.push_toast(m.toast.export_failed, Some(error));
            }
        }
        Task::none()
    }

    pub(super) fn import_requested(&mut self) -> Task<Message> {
        if !self.bootstrapped || self.recovery.is_some() {
            return Task::none();
        }
        let today = self.today.clone();
        let now_ms = self.now_millis();
        let title = messages(self.settings.locale)
            .transfer
            .import_title
            .to_owned();
        let dir = dialog_directory(self.storage_path());
        Task::perform(
            async move {
                let mut dialog = rfd::FileDialog::new()
                    .set_title(title)
                    .add_filter("JSON", &["json"]);
                if let Some(dir) = dir {
                    dialog = dialog.set_directory(dir);
                }
                let Some(path) = dialog.pick_file() else {
                    return Ok(None);
                };
                let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
                storage::parse_import_bytes(&bytes, &today, now_ms).map(Some)
            },
            Message::ImportPicked,
        )
    }

    pub(super) fn handle_import_picked(
        &mut self,
        result: Result<Option<StoredState>, String>,
    ) -> Task<Message> {
        match result {
            Ok(Some(state)) => {
                self.close_transient_for_dialog();
                self.transfer.pending_import = Some(state);
                self.transfer.import_choice = None;
                self.animations
                    .cancel_overlay_close(OverlayKind::ImportDialog);
            }
            Ok(None) => {}
            Err(error) => {
                let m = messages(self.settings.locale);
                self.push_toast(m.toast.import_failed, Some(error));
            }
        }
        Task::none()
    }

    pub(super) fn confirm_import(&mut self, replace: bool) {
        if self.transfer.pending_import.is_none()
            || self.animations.overlay_closing(OverlayKind::ImportDialog)
        {
            return;
        }
        self.transfer.import_choice = Some(if replace {
            ImportChoice::Replace
        } else {
            ImportChoice::Merge
        });
        self.animations.close_overlay(OverlayKind::ImportDialog);
    }

    pub(super) fn cancel_import(&mut self) {
        if self.transfer.pending_import.is_some()
            && !self.animations.overlay_closing(OverlayKind::ImportDialog)
        {
            self.transfer.import_choice = None;
            self.animations.close_overlay(OverlayKind::ImportDialog);
        }
    }

    pub(super) fn finish_import_close(&mut self) {
        let choice = self.transfer.import_choice.take();
        let Some(state) = self.transfer.pending_import.take() else {
            return;
        };
        let Some(choice) = choice else {
            return;
        };
        match choice {
            ImportChoice::Merge => {
                let summary = merge_imported_data(&mut self.data, &state.data);
                self.clear_batch_selection();
                self.mark_dirty();
                let m = messages(self.settings.locale);
                let description =
                    (m.transfer.merge_result)(summary.lists_added, summary.tasks_added);
                self.push_toast(m.toast.imported, Some(description));
            }
            ImportChoice::Replace => {
                self.apply_loaded_snapshot(state);
                self.mark_dirty();
                let title = messages(self.settings.locale).toast.imported;
                self.push_toast(title, None);
            }
        }
    }

    fn close_transient_for_dialog(&mut self) {
        self.settings_menu = None;
        self.toolbar_menu = None;
        self.list_menu_open = None;
        self.batch.menu = None;
        self.inspector.menu_open = false;
        self.inspector.popover = None;
        self.close_context_menu();
    }
}
