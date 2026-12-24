//! Atomic same-directory file replacement and known-good `.bak` rotation.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::types::StorageError;

pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_else(|| "state".into());
    name.push(".bak");
    path.with_file_name(name)
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let parent = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent).map_err(io_error)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(io_error)?;
    temp.write_all(bytes).map_err(io_error)?;
    temp.as_file().sync_all().map_err(io_error)?;
    temp.persist(path).map_err(|error| io_error(error.error))?;
    Ok(())
}

/// Writes a new snapshot by rotating the previous *valid-looking* main file to `.bak` first,
/// then replacing the main file atomically via rename (`MoveFileExW` with replace on Windows).
pub fn write_with_backup(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    if let Ok(previous) = fs::read(path)
        && looks_like_stored_json(&previous)
    {
        let _ = atomic_write(&backup_path(path), &previous);
    }
    atomic_write(path, bytes)
}

#[derive(serde::Deserialize)]
struct StoredJsonProbe {
    #[serde(default)]
    version: Option<u64>,
    #[serde(default, deserialize_with = "present_json")]
    data: bool,
}

fn present_json<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Skip `data` without allocating a JSON DOM; `deserialize_with` keeps a
    // present `null` from being collapsed to `None` by `Option`.
    <serde::de::IgnoredAny as serde::Deserialize>::deserialize(deserializer)?;
    Ok(true)
}

pub(crate) fn looks_like_stored_json(bytes: &[u8]) -> bool {
    serde_json::from_slice::<StoredJsonProbe>(bytes)
        .is_ok_and(|probe| probe.version.is_some() && probe.data)
}

fn io_error(error: std::io::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_like_stored_json_matches_shape_rules_without_dom() {
        assert!(looks_like_stored_json(
            br#"{"version":1,"data":{"tasks":[1,2,3]}}"#
        ));
        assert!(looks_like_stored_json(br#"{"version":1,"data":null}"#));
        assert!(!looks_like_stored_json(br#"{"version":null,"data":{}}"#));
        assert!(!looks_like_stored_json(br#"{"version":"1","data":{}}"#));
        assert!(!looks_like_stored_json(br#"{"version":1}"#));
        assert!(!looks_like_stored_json(b"{not json"));
    }
}
