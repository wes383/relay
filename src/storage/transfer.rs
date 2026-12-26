//! JSON backup export and validated import (user-chosen files).

use std::path::Path;

use super::atomic::atomic_write;
use super::load::decode_bytes;
use super::sanitize::sanitize_loaded_state;
use super::types::{LoadFailureKind, StorageError, StoredState};

/// Writes a pretty-printed snapshot atomically to the chosen export path.
pub fn export_state_file(path: &Path, state: &StoredState) -> Result<(), StorageError> {
    let bytes = serde_json::to_vec_pretty(state)
        .map_err(|error| StorageError::Serialize(error.to_string()))?;
    atomic_write(path, &bytes)
}

/// Parses, migrates, and sanitizes an exported backup file. Any schema or JSON
/// error is returned as a human-readable detail and leaves current data untouched.
pub fn parse_import_bytes(bytes: &[u8], today: &str, now_ms: i64) -> Result<StoredState, String> {
    let (mut state, _) = decode_bytes(bytes).map_err(|(kind, detail)| match kind {
        LoadFailureKind::UnsupportedVersion(version) => {
            format!("unsupported backup version {version}: {detail}")
        }
        _ => detail,
    })?;
    sanitize_loaded_state(&mut state, today, now_ms);
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{StoredState, UserSettings};

    #[test]
    fn export_then_parse_round_trips_state() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("relay-export.json");
        let state = StoredState::fresh("2026-12-26", UserSettings::default());
        export_state_file(&path, &state).expect("export");
        let bytes = std::fs::read(&path).expect("read export");
        let parsed = parse_import_bytes(&bytes, "2026-12-26", 0).expect("parse");
        assert_eq!(parsed.data, state.data);
        assert_eq!(parsed.settings.locale, state.settings.locale);
    }

    #[test]
    fn parse_rejects_corrupt_and_future_versions() {
        assert!(parse_import_bytes(b"not json", "2026-12-26", 0).is_err());
        let future = br#"{"version":99,"data":{"lists":[],"tasks":[]}}"#;
        let error = parse_import_bytes(future, "2026-12-26", 0).expect_err("future version");
        assert!(error.contains("99"));
    }
}
