//! Synchronous storage primitives. Callers run these inside background `Task`s.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::atomic::{atomic_write, backup_path, write_with_backup};
use super::migrate::migrate_value;
use super::sanitize::sanitize_loaded_state;
use super::types::{
    LoadFailure, LoadFailureKind, LoadOutcome, LoadStatus, STORAGE_VERSION, StorageError,
    StoredState, UserSettings, WorkspaceLayout,
};
use crate::logic::startup::LastVisitedView;
use crate::logic::workspace_data::AppData;

pub fn load_state(
    path: Option<&Path>,
    today: &str,
    fallback_settings: UserSettings,
    now_ms: i64,
) -> LoadOutcome {
    let Some(path) = path else {
        return LoadOutcome {
            state: StoredState::fresh(today, fallback_settings),
            status: LoadStatus::NoPath,
            backup_state: None,
            needs_writeback: false,
        };
    };

    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return LoadOutcome {
                state: StoredState::fresh(today, fallback_settings),
                status: LoadStatus::Ready { seeded: true },
                backup_state: load_backup_state(path, today, now_ms),
                needs_writeback: true,
            };
        }
        Err(error) => {
            return failure_outcome(
                path,
                LoadFailureKind::ReadFailed,
                error.to_string(),
                today,
                fallback_settings,
                now_ms,
            );
        }
    };

    match decode_bytes(&bytes) {
        Ok((mut state, migrated_from)) => {
            let repaired = sanitize_loaded_state(&mut state, today, now_ms);
            let needs_writeback = migrated_from.is_some() || repaired;
            LoadOutcome {
                state,
                status: LoadStatus::Ready { seeded: false },
                backup_state: None,
                needs_writeback,
            }
        }
        Err((kind, detail)) => {
            failure_outcome(path, kind, detail, today, fallback_settings, now_ms)
        }
    }
}

/// Borrowed view of the persisted payload; serializes to the same bytes as
/// `StoredState` without cloning `AppData`.
#[derive(serde::Serialize)]
struct BorrowedStoredState<'a> {
    version: u32,
    data: &'a AppData,
    settings: &'a UserSettings,
    layout: WorkspaceLayout,
    last_visited: &'a LastVisitedView,
}

/// Serializes the current workspace state in place so autosave does not deep-clone `AppData`.
pub fn encode_state(
    data: &AppData,
    settings: &UserSettings,
    layout: WorkspaceLayout,
    last_visited: &LastVisitedView,
) -> Result<Vec<u8>, StorageError> {
    let state = BorrowedStoredState {
        version: STORAGE_VERSION,
        data,
        settings,
        layout: layout.normalized(),
        last_visited,
    };
    serde_json::to_vec(&state).map_err(|error| StorageError::Serialize(error.to_string()))
}

/// Atomically writes pre-serialized state bytes, rotating the previous valid file to `.bak`.
pub fn save_state_bytes(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    write_with_backup(path, bytes)
}

pub fn save_state(path: &Path, state: &StoredState) -> Result<(), StorageError> {
    let bytes =
        serde_json::to_vec(state).map_err(|error| StorageError::Serialize(error.to_string()))?;
    save_state_bytes(path, &bytes)
}

pub fn load_backup_state(path: &Path, today: &str, now_ms: i64) -> Option<StoredState> {
    let bytes = fs::read(backup_path(path)).ok()?;
    let (mut state, _) = decode_bytes(&bytes).ok()?;
    sanitize_loaded_state(&mut state, today, now_ms);
    Some(state)
}

/// Moves an existing `state.json` aside to a unique sibling name using an atomic rename.
/// Never deletes the original bytes. Returns `Ok(None)` when no file exists.
pub fn quarantine_existing(
    path: &Path,
    tag: &str,
    now_ms: i64,
) -> Result<Option<PathBuf>, StorageError> {
    match fs::metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(StorageError::Io(error.to_string())),
        Ok(_) => {}
    }
    let dest = unique_sibling(path, tag, now_ms);
    fs::rename(path, &dest).map_err(|error| StorageError::Io(error.to_string()))?;
    Ok(Some(dest))
}

pub fn reset_with_fresh_state(
    path: &Path,
    today: &str,
    settings: UserSettings,
    now_ms: i64,
) -> Result<StoredState, StorageError> {
    quarantine_existing(path, "quarantined", now_ms)?;
    let fresh = StoredState::fresh_with_clock(today, settings, now_ms);
    save_state(path, &fresh)?;
    Ok(fresh)
}

pub fn restore_backup_to_main(
    path: &Path,
    backup: &StoredState,
    today: &str,
    now_ms: i64,
) -> Result<StoredState, StorageError> {
    quarantine_existing(path, "corrupt", now_ms)?;
    let mut restored = backup.clone();
    sanitize_loaded_state(&mut restored, today, now_ms);
    save_state(path, &restored)?;
    Ok(restored)
}

/// Copies the raw bytes of the on-disk file to a new sibling file for manual inspection/recovery.
pub fn export_raw_state(path: &Path, now_ms: i64) -> Result<PathBuf, StorageError> {
    let bytes = fs::read(path).map_err(|error| StorageError::Io(error.to_string()))?;
    let dest = unique_sibling(path, "export", now_ms);
    atomic_write(&dest, &bytes)?;
    Ok(dest)
}

#[derive(serde::Deserialize)]
struct VersionProbe {
    #[serde(default)]
    version: Option<u64>,
}

pub(super) fn decode_bytes(
    bytes: &[u8],
) -> Result<(StoredState, Option<u32>), (LoadFailureKind, String)> {
    // Current-schema files deserialize straight from bytes without a `Value` DOM.
    // Non-u64 or missing versions fall through to the legacy migration path.
    if let Ok(probe) = serde_json::from_slice::<VersionProbe>(bytes)
        && probe.version.unwrap_or(0) == u64::from(STORAGE_VERSION)
    {
        return serde_json::from_slice::<StoredState>(bytes)
            .map(|state| (state, None))
            .map_err(|error| {
                (
                    LoadFailureKind::CorruptFile,
                    format!("schema mismatch: {error}"),
                )
            });
    }
    decode_via_value(bytes)
}

fn decode_via_value(bytes: &[u8]) -> Result<(StoredState, Option<u32>), (LoadFailureKind, String)> {
    let value: Value = serde_json::from_slice(bytes).map_err(|error| {
        (
            LoadFailureKind::CorruptFile,
            format!("invalid JSON: {error}"),
        )
    })?;
    let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
    let (migrated, migrated_from) = migrate_value(value, version)?;
    let state: StoredState = serde_json::from_value(migrated).map_err(|error| {
        (
            LoadFailureKind::CorruptFile,
            format!("schema mismatch: {error}"),
        )
    })?;
    Ok((state, migrated_from))
}

fn failure_outcome(
    path: &Path,
    kind: LoadFailureKind,
    detail: String,
    today: &str,
    fallback_settings: UserSettings,
    now_ms: i64,
) -> LoadOutcome {
    let backup_state = load_backup_state(path, today, now_ms);
    let backup_available = backup_state.is_some();
    LoadOutcome {
        state: StoredState::fresh(today, fallback_settings),
        status: LoadStatus::LoadFailed(LoadFailure {
            kind,
            detail,
            backup_available,
        }),
        backup_state,
        needs_writeback: false,
    }
}

fn unique_sibling(path: &Path, tag: &str, now_ms: i64) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "state".to_string());
    let ext = path
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    for attempt in 0..1000_u32 {
        let suffix = if attempt == 0 {
            format!("{tag}-{now_ms}")
        } else {
            format!("{tag}-{now_ms}-{attempt}")
        };
        let candidate = path.with_file_name(format!("{stem}.{suffix}{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    path.with_file_name(format!("{stem}.{tag}-{now_ms}-fallback{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::i18n::Locale;
    use crate::logic::workspace_data::create_initial_data_with_clock;

    #[test]
    fn encode_state_matches_stored_state_serialization_and_normalizes_layout() {
        let data = create_initial_data_with_clock("2026-12-25", Locale::En, 42);
        let settings = UserSettings::default();
        let layout = WorkspaceLayout {
            sidebar_width: 9_999,
            ..WorkspaceLayout::default()
        };
        let last_visited = LastVisitedView::default();
        let borrowed = encode_state(&data, &settings, layout, &last_visited).unwrap();
        let owned =
            serde_json::to_vec(&StoredState::new(data, settings, layout, last_visited)).unwrap();
        assert_eq!(borrowed, owned);
    }

    #[test]
    fn old_state_without_startup_fields_loads_defaults() {
        let full = serde_json::to_value(StoredState::default()).unwrap();
        let mut settings = full["settings"].as_object().unwrap().clone();
        settings.remove("startup_view");
        settings.remove("startup_list_id");
        settings.remove("default_view_mode");
        let parsed: UserSettings = serde_json::from_value(Value::Object(settings)).unwrap();
        assert_eq!(parsed.startup_view, crate::logic::startup::StartupView::All);
        assert_eq!(parsed.startup_list_id, None);
        assert_eq!(
            parsed.default_view_mode,
            crate::logic::workspace_data::ViewMode::List
        );

        let mut old = full.as_object().unwrap().clone();
        old.remove("last_visited");
        let state: StoredState = serde_json::from_value(Value::Object(old)).unwrap();
        assert_eq!(state.last_visited, LastVisitedView::default());
    }
}
