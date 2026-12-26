use std::fs;

use tempfile::TempDir;

use relay_desktop::logic::date_format::DateFieldOrder;
use relay_desktop::logic::i18n::Locale;
use relay_desktop::logic::recurrence::{RecurrenceFreq, RecurrenceRule};
use relay_desktop::logic::startup::StartupView;
use relay_desktop::logic::theme::ThemePreference;
use relay_desktop::logic::time_format::TimeFormatPreference;
use relay_desktop::logic::week_start::WeekStart;
use relay_desktop::logic::workspace_data::{
    AppData, ListIconKey, NavId, Subtask, TaskPriority, ViewMode, create_initial_data,
};
use relay_desktop::storage::{
    INSPECTOR_MAX_WIDTH, INSPECTOR_MIN_WIDTH, LoadFailureKind, LoadStatus, SIDEBAR_MAX_WIDTH,
    SIDEBAR_MIN_WIDTH, StoredState, UserSettings, WorkspaceLayout, export_raw_state, load_state,
    reset_with_fresh_state, restore_backup_to_main, save_state,
};

const TODAY: &str = "2026-12-23";
const NOW_MS: i64 = 1_700_000_000_000;

fn assert_seed_matches(actual: AppData, expected: AppData) {
    let mut actual = actual;
    let mut expected = expected;
    for task in &mut actual.tasks {
        task.created_at = 0;
    }
    for task in &mut expected.tasks {
        task.created_at = 0;
    }
    assert_eq!(actual, expected);
}

fn sample_settings() -> UserSettings {
    UserSettings {
        locale: Locale::Zh,
        theme: ThemePreference::Dark,
        date_format: DateFieldOrder::Dmy,
        time_format: TimeFormatPreference::H12,
        week_start: WeekStart::Sunday,
        ..UserSettings::default()
    }
}

fn sample_state() -> StoredState {
    let mut data = create_initial_data(TODAY, Locale::Zh);
    let task = data.tasks.first_mut().unwrap();
    task.recurrence = Some(RecurrenceRule {
        freq: RecurrenceFreq::Weekly,
        interval: 2,
        weekdays: Some(vec![1, 3, 5]),
        anchor_day: Some(15),
        end_date: Some("2027-01-31".to_string()),
        max_occurrences: Some(8),
    });
    task.recurrence_index = Some(2);
    task.series_id = Some("series-1".to_string());
    task.subtasks.push(Subtask {
        id: "sub-x".to_string(),
        title: "测试子任务".to_string(),
        done: true,
    });
    StoredState::new(
        data,
        sample_settings(),
        WorkspaceLayout {
            sidebar_collapsed: true,
            sidebar_width: 300,
            inspector_width: 480,
        },
        Default::default(),
    )
}

fn load(path: &std::path::Path) -> relay_desktop::storage::LoadOutcome {
    load_state(
        Some(path),
        TODAY,
        UserSettings::detect_from_languages(&["en-US"]),
        NOW_MS,
    )
}

#[test]
fn state_round_trip_preserves_data_settings_and_layout() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("nested").join("state.json");
    let saved = sample_state();

    save_state(&path, &saved).unwrap();
    assert!(
        !path.with_file_name("state.json.bak").exists(),
        "no .bak on first save"
    );
    let loaded = load(&path);

    assert_eq!(loaded.status, LoadStatus::Ready { seeded: false });
    assert!(!loaded.needs_writeback);
    assert_eq!(loaded.state, saved);
}

#[test]
fn missing_file_seeds_in_memory_without_touching_disk() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let fallback = UserSettings::detect_from_languages(&["en-US"]);
    let loaded = load(&path);

    assert_eq!(loaded.status, LoadStatus::Ready { seeded: true });
    assert!(loaded.needs_writeback);
    assert!(
        !path.exists(),
        "load_state must never write to disk synchronously"
    );
    assert_eq!(loaded.state.settings, fallback);
    assert_eq!(loaded.state.layout, WorkspaceLayout::default());
    assert_seed_matches(
        loaded.state.data,
        create_initial_data(TODAY, fallback.locale),
    );
}

#[test]
fn corrupt_file_is_never_overwritten_on_load() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let raw = b"{ definitely not json";
    fs::write(&path, raw).unwrap();

    let loaded = load(&path);
    let LoadStatus::LoadFailed(failure) = loaded.status else {
        panic!("expected LoadFailed, got {loaded:?}");
    };
    assert_eq!(failure.kind, LoadFailureKind::CorruptFile);
    assert!(!failure.backup_available);
    assert!(loaded.backup_state.is_none());
    assert!(!loaded.needs_writeback);
    assert_eq!(
        fs::read(&path).unwrap(),
        raw,
        "original bytes must stay untouched"
    );
}

#[test]
fn unreadable_file_is_reported_as_read_failure_without_overwrite() {
    let temp = TempDir::new().unwrap();
    // Reading a directory fails with a non-NotFound IO error on both Windows and Unix.
    let path = temp.path().join("state.json");
    fs::create_dir(&path).unwrap();

    let loaded = load(&path);
    let LoadStatus::LoadFailed(failure) = loaded.status else {
        panic!("expected LoadFailed");
    };
    assert_eq!(failure.kind, LoadFailureKind::ReadFailed);
    assert!(!loaded.needs_writeback);
    assert!(path.is_dir());
}

#[test]
fn unsupported_version_is_preserved_and_reported() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let mut state = sample_state();
    state.version = 99;
    let raw = serde_json::to_vec_pretty(&state).unwrap();
    fs::write(&path, &raw).unwrap();

    let loaded = load(&path);
    let LoadStatus::LoadFailed(failure) = loaded.status else {
        panic!("expected LoadFailed");
    };
    assert_eq!(failure.kind, LoadFailureKind::UnsupportedVersion(99));
    assert!(!loaded.needs_writeback);
    assert_eq!(fs::read(&path).unwrap(), raw);
}

#[test]
fn backup_rotation_recovers_good_state_and_quarantines_corrupt_main() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let first = sample_state();
    save_state(&path, &first).unwrap();

    let mut second = first.clone();
    second.data.tasks.truncate(3);
    second.settings.theme = ThemePreference::Light;
    save_state(&path, &second).unwrap();

    let corrupt_bytes = b"corrupted by partial write";
    fs::write(&path, corrupt_bytes).unwrap();

    let loaded = load(&path);
    let LoadStatus::LoadFailed(failure) = loaded.status else {
        panic!("expected LoadFailed");
    };
    assert!(failure.backup_available);
    assert_eq!(loaded.backup_state.as_ref(), Some(&first));

    let exported = export_raw_state(&path, NOW_MS).unwrap();
    assert_eq!(fs::read(exported).unwrap(), corrupt_bytes);
    assert_eq!(
        fs::read(&path).unwrap(),
        corrupt_bytes,
        "export must not touch original"
    );

    let restored = restore_backup_to_main(
        &path,
        loaded.backup_state.as_ref().unwrap(),
        TODAY,
        NOW_MS + 1,
    )
    .unwrap();
    assert_eq!(restored, first);
    assert_eq!(load(&path).state, first);

    let quarantined: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().contains(".corrupt-"))
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(
        quarantined.len(),
        1,
        "corrupt original must be preserved by rename"
    );
    assert_eq!(fs::read(&quarantined[0]).unwrap(), corrupt_bytes);
}

#[test]
fn explicit_fresh_start_quarantines_existing_file_first() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    fs::write(&path, "broken original").unwrap();

    let fresh = reset_with_fresh_state(&path, TODAY, sample_settings(), NOW_MS).unwrap();
    assert_eq!(fresh.settings, sample_settings());
    assert_eq!(load(&path).status, LoadStatus::Ready { seeded: false });

    let files: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let preserved = files.iter().find(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().contains(".quarantined-"))
            .unwrap_or(false)
    });
    let preserved = preserved.expect("original must be quarantined, not deleted");
    assert_eq!(fs::read(preserved).unwrap(), b"broken original");
}

#[test]
fn legacy_v0_and_missing_fields_migrate_via_serde_defaults() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let original = sample_state();

    let mut value: serde_json::Value = serde_json::to_value(&original).unwrap();
    let object = value.as_object_mut().unwrap();
    object.remove("version");
    // Simulate a legacy pre-`data` layout with root tasks/lists plus omitted fields.
    let mut data = object.remove("data").unwrap();
    let data_obj = data.as_object_mut().unwrap();
    data_obj["tasks"][0]["description"] = serde_json::Value::Null;
    data_obj["tasks"][0]
        .as_object_mut()
        .unwrap()
        .remove("description");
    data_obj["tasks"][0]
        .as_object_mut()
        .unwrap()
        .remove("subtasks");
    data_obj["tasks"][0]
        .as_object_mut()
        .unwrap()
        .remove("priority");
    let settings_obj = object["settings"].as_object_mut().unwrap();
    settings_obj.remove("theme");
    object.insert("tasks".to_string(), data["tasks"].clone());
    object.insert("lists".to_string(), data["lists"].clone());
    fs::write(&path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();

    let loaded = load(&path);
    assert_eq!(loaded.status, LoadStatus::Ready { seeded: false });
    assert!(
        loaded.needs_writeback,
        "migrated snapshot should be persisted back"
    );
    assert_eq!(
        loaded.state.version,
        relay_desktop::storage::STORAGE_VERSION
    );
    assert_eq!(loaded.state.data.tasks.len(), original.data.tasks.len());
    assert_eq!(loaded.state.data.lists, original.data.lists);
    assert_eq!(loaded.state.data.tasks[0].priority, TaskPriority::P4);
    assert_eq!(loaded.state.data.tasks[0].description, "");
    assert_eq!(loaded.state.settings.theme, ThemePreference::System);
}

#[test]
fn semantic_repairs_keep_tasks_and_repair_ids_and_list_refs() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let mut state = sample_state();
    state.data.lists.clear();
    for (index, task) in state.data.tasks.iter_mut().enumerate() {
        if index % 2 == 0 {
            task.list_id = "missing-list".to_string();
        }
        if index > 1 {
            task.id = "duplicate-id".to_string();
        }
    }
    let task_count = state.data.tasks.len();
    let titles: Vec<_> = state.data.tasks.iter().map(|t| t.title.clone()).collect();
    save_state(&path, &state).unwrap();

    let loaded = load(&path);
    assert_eq!(loaded.status, LoadStatus::Ready { seeded: false });
    assert!(loaded.needs_writeback);
    assert!(!loaded.state.data.lists.is_empty());
    assert_eq!(loaded.state.data.tasks.len(), task_count);
    let after_titles: Vec<_> = loaded
        .state
        .data
        .tasks
        .iter()
        .map(|t| t.title.clone())
        .collect();
    assert_eq!(after_titles, titles, "repair must not drop user tasks");
    let list_ids: std::collections::HashSet<_> = loaded
        .state
        .data
        .lists
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    let task_ids: std::collections::HashSet<_> = loaded
        .state
        .data
        .tasks
        .iter()
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(
        task_ids.len(),
        task_count,
        "duplicate task ids must be deduplicated"
    );
    assert!(
        loaded
            .state
            .data
            .tasks
            .iter()
            .all(|t| list_ids.contains(t.list_id.as_str()))
    );
}

#[test]
fn loading_clamps_out_of_range_layout_widths() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("state.json");
    let mut state = sample_state();
    state.layout = WorkspaceLayout {
        sidebar_collapsed: true,
        sidebar_width: 10,
        inspector_width: 9999,
    };
    save_state(&path, &state).unwrap();
    let loaded = load(&path);
    assert!(loaded.state.layout.sidebar_collapsed);
    assert_eq!(loaded.state.layout.sidebar_width, SIDEBAR_MIN_WIDTH);
    assert_eq!(loaded.state.layout.inspector_width, INSPECTOR_MAX_WIDTH);
    assert!(loaded.needs_writeback);

    let mut wider = sample_state();
    wider.layout.sidebar_width = 9999;
    wider.layout.inspector_width = 10;
    save_state(&path, &wider).unwrap();
    let loaded = load(&path);
    assert_eq!(loaded.state.layout.sidebar_width, SIDEBAR_MAX_WIDTH);
    assert_eq!(loaded.state.layout.inspector_width, INSPECTOR_MIN_WIDTH);
}

#[test]
fn failed_atomic_persist_leaves_existing_target_intact_and_no_temp_files() {
    let temp = TempDir::new().unwrap();
    let target = temp.path().join("occupied");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("child"), b"keep").unwrap();
    let before_entries = fs::read_dir(temp.path()).unwrap().count();

    let result = save_state(&target, &sample_state());
    assert!(
        result.is_err(),
        "persist over a non-empty directory must fail"
    );
    assert_eq!(
        fs::read_dir(temp.path()).unwrap().count(),
        before_entries,
        "NamedTempFile must clean up its temporary file on failure"
    );
    assert_eq!(fs::read(target.join("child")).unwrap(), b"keep");
}

#[test]
fn serialized_tokens_are_stable_and_readable() {
    assert_eq!(
        serde_json::to_string(&ListIconKey::ShoppingCart).unwrap(),
        "\"shopping-cart\""
    );
    assert_eq!(serde_json::to_string(&TaskPriority::P2).unwrap(), "\"p2\"");
    assert_eq!(
        serde_json::to_string(&RecurrenceFreq::Weekly).unwrap(),
        "\"weekly\""
    );
    assert_eq!(
        serde_json::to_string(&StartupView::LastVisited).unwrap(),
        "\"last_visited\""
    );
    assert_eq!(
        serde_json::to_string(&ViewMode::Board).unwrap(),
        "\"board\""
    );
    assert_eq!(
        serde_json::to_string(&NavId::MyTasks).unwrap(),
        "\"my-tasks\""
    );
    assert_eq!(
        serde_json::to_string(&sample_settings()).unwrap(),
        "{\"locale\":\"zh\",\"theme\":\"dark\",\"date_format\":\"DMY\",\"time_format\":\"12h\",\"week_start\":\"sunday\",\"startup_view\":\"all\",\"startup_list_id\":null,\"default_view_mode\":\"list\",\"close_to_tray\":false,\"global_quick_capture\":true}"
    );
}

#[test]
fn settings_detection_matches_browser_language_defaults() {
    let zh = UserSettings::detect_from_languages(&["zh-CN"]);
    assert_eq!(zh.locale, Locale::Zh);
    assert_eq!(zh.theme, ThemePreference::System);
    assert_eq!(zh.date_format, DateFieldOrder::Ymd);
    assert_eq!(zh.time_format, TimeFormatPreference::H24);
    assert_eq!(zh.week_start, WeekStart::Monday);

    let en = UserSettings::detect_from_languages(&["en-US"]);
    assert_eq!(en.locale, Locale::En);
    assert_eq!(en.date_format, DateFieldOrder::Mdy);
    assert_eq!(en.time_format, TimeFormatPreference::H12);
    assert_eq!(en.week_start, WeekStart::Sunday);
}
