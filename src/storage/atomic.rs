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

pub(crate) fn looks_like_stored_json(bytes: &[u8]) -> bool {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return false;
    };
    value
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .is_some()
        && value.get("data").is_some()
}

fn io_error(error: std::io::Error) -> StorageError {
    StorageError::Io(error.to_string())
}
