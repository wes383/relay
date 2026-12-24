//! Schema version migration chain on raw JSON before typed deserialization.

use serde_json::{Map, Value};

use super::types::{LoadFailureKind, STORAGE_VERSION};

type MigrationError = (LoadFailureKind, String);

pub fn migrate_value(
    mut value: Value,
    from_version: u64,
) -> Result<(Value, Option<u32>), MigrationError> {
    if from_version > u64::from(STORAGE_VERSION) {
        let found = u32::try_from(from_version).unwrap_or(u32::MAX);
        return Err((
            LoadFailureKind::UnsupportedVersion(found),
            format!("stored schema version {found} is newer than supported {STORAGE_VERSION}"),
        ));
    }
    let mut current = from_version;
    let mut first_from: Option<u32> = None;
    while current < u64::from(STORAGE_VERSION) {
        if first_from.is_none() {
            first_from = Some(u32::try_from(current).unwrap_or(0));
        }
        match current {
            0 => {
                if !value.is_object() {
                    return Err((
                        LoadFailureKind::CorruptFile,
                        "stored root value must be a JSON object".to_string(),
                    ));
                }
                migrate_v0_to_v1(&mut value);
                current = 1;
            }
            other => {
                return Err((
                    LoadFailureKind::CorruptFile,
                    format!("no migration path from schema version {other}"),
                ));
            }
        }
    }
    Ok((value, first_from))
}

/// Legacy pre-versioned payloads (`version` absent or `0`) are lifted to v1.
/// Root-level `lists`/`tasks` (if ever emitted) are wrapped into `data`, and all
/// other omitted fields are filled by `#[serde(default)]` on the model structs.
fn migrate_v0_to_v1(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    if object.get("data").is_none()
        && let Some(tasks) = object.remove("tasks")
    {
        let mut data = Map::new();
        if let Some(lists) = object.remove("lists") {
            data.insert("lists".to_string(), lists);
        }
        data.insert("tasks".to_string(), tasks);
        object.insert("data".to_string(), Value::Object(data));
    }
    object.insert("version".to_string(), Value::from(STORAGE_VERSION));
}
