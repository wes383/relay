//! Versioned JSON persistence for workspace data, user settings, and layout.
//!
//! Disk safety invariants:
//! - Writes go through a temp file + flush + atomic rename, with a `.bak` of the previous good file.
//! - Only an absent file (`NotFound`) may auto-seed and autosave. Read, parse, or version failures
//!   leave the original bytes untouched until the user explicitly chooses a recovery action.

mod atomic;
mod load;
mod migrate;
mod sanitize;
mod transfer;
mod types;

pub use crate::logic::layout::{
    INSPECTOR_DEFAULT_WIDTH, INSPECTOR_MAX_WIDTH, INSPECTOR_MIN_WIDTH, SIDEBAR_DEFAULT_WIDTH,
    SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH,
};
pub use crate::logic::persistence::SaveDebounce;

pub use self::types::{
    LoadFailure, LoadFailureKind, LoadOutcome, LoadStatus, STORAGE_APP_DIR, STORAGE_FILE_NAME,
    STORAGE_VERSION, StorageError, StoredState, UserSettings, WorkspaceLayout,
};

pub use self::load::{
    encode_state, export_raw_state, load_backup_state, load_state, quarantine_existing,
    reset_with_fresh_state, restore_backup_to_main, save_state, save_state_bytes,
};
pub use self::transfer::{export_state_file, parse_import_bytes};

use std::path::PathBuf;

use directories::BaseDirs;

/// `state.json` under the platform data directory (`%APPDATA%/Relay` on Windows).
pub fn state_file_path() -> Option<PathBuf> {
    BaseDirs::new().map(|dirs| {
        dirs.data_dir()
            .join(STORAGE_APP_DIR)
            .join(STORAGE_FILE_NAME)
    })
}
