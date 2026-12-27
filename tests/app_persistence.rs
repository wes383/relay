//! Integration tests driving `RelayApp::update` for persistence and close flush.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use iced::theme::Mode;
use tempfile::TempDir;

use relay_desktop::app::{BootConfig, Message, RelayApp};
use relay_desktop::logic::clock::Clock;
use relay_desktop::logic::i18n::Locale;
use relay_desktop::logic::theme::ThemePreference;
use relay_desktop::storage::{self, StoredState, UserSettings};

const TODAY: &str = "2026-12-23";
const BASE_WALL_MS: i64 = 1_700_000_000_000;

static CLOCK_BASE_INSTANT: OnceLock<Instant> = OnceLock::new();
static CLOCK_OFFSET_MS: AtomicI64 = AtomicI64::new(0);
static CLOCK_LOCK: Mutex<()> = Mutex::new(());

fn lock_clock() -> MutexGuard<'static, ()> {
    let guard = CLOCK_LOCK
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    CLOCK_OFFSET_MS.store(0, Ordering::Relaxed);
    guard
}

fn advance_ms(ms: i64) {
    CLOCK_OFFSET_MS.fetch_add(ms, Ordering::Relaxed);
}

fn test_clock() -> Clock {
    Clock::new(
        || BASE_WALL_MS + CLOCK_OFFSET_MS.load(Ordering::Relaxed),
        || {
            CLOCK_BASE_INSTANT.get_or_init(Instant::now).to_owned()
                + Duration::from_millis(CLOCK_OFFSET_MS.load(Ordering::Relaxed) as u64)
        },
    )
}

fn send(app: &mut RelayApp, message: Message) {
    let _ = app.update(message);
}

fn settings_en() -> UserSettings {
    UserSettings {
        theme: ThemePreference::System,
        locale: Locale::En,
        ..UserSettings::default()
    }
}

fn boot_loaded(path: &Path) -> RelayApp {
    let config = BootConfig {
        storage_path: Some(path.to_path_buf()),
        fixed_today: Some(TODAY.to_owned()),
        clock: test_clock(),
        settings_override: Some(settings_en()),
        persist: true,
        system_mode: Some(Mode::Light),
        ..BootConfig::default()
    };
    let (mut app, _boot_task) = RelayApp::boot_with(config);
    assert!(!app.is_bootstrapped());
    let outcome = storage::load_state(Some(path), TODAY, settings_en(), test_clock().now_millis());
    send(&mut app, Message::InitialStateLoaded(Box::new(outcome)));
    assert!(app.is_bootstrapped());
    assert!(app.recovery().is_none());
    app
}

fn mark_dirty_via_edit(app: &mut RelayApp, task_index: usize) {
    let task_id = app.data.tasks[task_index].id.clone();
    send(app, Message::ToggleTask(task_id));
}

fn complete_save_to_disk(app: &mut RelayApp, snapshot: &StoredState) {
    let seq = app.save_in_flight().expect("a save should be in flight");
    let path: PathBuf = app.storage_path().expect("storage path").to_path_buf();
    let result = storage::save_state(&path, snapshot).map_err(|error| error.to_string());
    send(app, Message::PersistFinished(seq, result));
}

#[test]
fn missing_file_seeds_once_and_persists_initial_snapshot() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut app = boot_loaded(&path);
    assert!(app.autosave_allowed());
    assert!(app.storage_path().is_some());

    advance_ms(600);
    send(&mut app, Message::FrameTick);
    assert_eq!(app.save_in_flight(), Some(1));
    let snapshot = app.snapshot();
    complete_save_to_disk(&mut app, &snapshot);
    assert_eq!(app.save_in_flight(), None);
    assert_eq!(app.save_error(), None);

    let reloaded =
        storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    assert_eq!(reloaded.state.data.tasks.len(), snapshot.data.tasks.len());
}

#[test]
fn healthy_existing_file_loads_cleanly_without_writeback() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut preset = StoredState::fresh(TODAY, settings_en());
    preset.data.tasks[0].title = "Keep my custom title".to_owned();
    storage::save_state(&path, &preset).unwrap();

    let mut app = boot_loaded(&path);
    assert_eq!(app.data.tasks[0].title, "Keep my custom title");
    assert!(app.autosave_allowed());
    advance_ms(10_000);
    send(&mut app, Message::FrameTick);
    assert_eq!(app.save_in_flight(), None);
}

#[test]
fn single_writer_serializes_overlapping_edits_and_ignores_stale_completions() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    storage::save_state(&path, &StoredState::fresh(TODAY, settings_en())).unwrap();
    let mut app = boot_loaded(&path);

    mark_dirty_via_edit(&mut app, 0);
    advance_ms(600);
    send(&mut app, Message::FrameTick);
    let snap1 = app.snapshot();
    assert_eq!(app.save_in_flight(), Some(1));

    mark_dirty_via_edit(&mut app, 1);
    advance_ms(600);
    send(&mut app, Message::FrameTick);
    assert_eq!(
        app.save_in_flight(),
        Some(1),
        "no overlapping write while one is in flight"
    );

    send(&mut app, Message::PersistFinished(1, Ok(())));
    assert_eq!(
        app.save_in_flight(),
        Some(2),
        "dirty edits during write chain next save"
    );

    send(&mut app, Message::PersistFinished(1, Ok(())));
    assert_eq!(app.save_in_flight(), Some(2), "stale completion is ignored");

    storage::save_state(&path, &snap1).unwrap();
    let latest = app.snapshot();
    complete_save_to_disk(&mut app, &latest);
    assert_eq!(app.save_in_flight(), None);

    let reloaded =
        storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    assert_eq!(reloaded.state.data.tasks, app.data.tasks);

    // An edit made just before write completion (debounce window still active)
    // is batched until the debounce expires rather than written immediately.
    mark_dirty_via_edit(&mut app, 2);
    advance_ms(600);
    send(&mut app, Message::FrameTick);
    assert_eq!(app.save_in_flight(), Some(3));
    advance_ms(100);
    mark_dirty_via_edit(&mut app, 3);
    advance_ms(400);
    send(&mut app, Message::PersistFinished(3, Ok(())));
    assert_eq!(app.save_in_flight(), None);
    advance_ms(150);
    send(&mut app, Message::FrameTick);
    assert_eq!(
        app.save_in_flight(),
        Some(4),
        "debounce expiry flushes batched edit"
    );
    let final_snap = app.snapshot();
    complete_save_to_disk(&mut app, &final_snap);
    assert_eq!(app.save_in_flight(), None);
}

#[test]
fn save_failure_backs_off_and_manual_retry_bypasses_delay() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    storage::save_state(&path, &StoredState::fresh(TODAY, settings_en())).unwrap();
    let mut app = boot_loaded(&path);

    mark_dirty_via_edit(&mut app, 0);
    advance_ms(600);
    send(&mut app, Message::FrameTick);
    send(
        &mut app,
        Message::PersistFinished(1, Err("disk full".to_owned())),
    );
    assert_eq!(app.save_error(), Some("disk full"));
    assert_eq!(app.save_in_flight(), None);

    advance_ms(1_500);
    send(&mut app, Message::FrameTick);
    assert_eq!(
        app.save_in_flight(),
        None,
        "retry must respect base backoff"
    );

    advance_ms(600);
    send(&mut app, Message::FrameTick);
    assert_eq!(
        app.save_in_flight(),
        Some(2),
        "retry fires after 2s backoff"
    );

    send(
        &mut app,
        Message::PersistFinished(2, Err("still locked".to_owned())),
    );
    assert_eq!(app.save_error(), Some("still locked"));
    send(&mut app, Message::RetrySaveNow);
    assert_eq!(
        app.save_in_flight(),
        Some(3),
        "manual retry starts immediately"
    );

    let snap = app.snapshot();
    complete_save_to_disk(&mut app, &snap);
    assert_eq!(app.save_error(), None);
    assert_eq!(app.save_in_flight(), None);
}

#[test]
fn clean_close_exits_without_redundant_save_and_dirty_close_flushes_first() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    storage::save_state(&path, &StoredState::fresh(TODAY, settings_en())).unwrap();

    let mut clean = boot_loaded(&path);
    send(&mut clean, Message::CloseRequested);
    assert!(clean.exit_requested());
    assert_eq!(clean.save_in_flight(), None);

    let mut dirty = boot_loaded(&path);
    mark_dirty_via_edit(&mut dirty, 0);
    send(&mut dirty, Message::CloseRequested);
    assert!(!dirty.exit_requested());
    assert_eq!(dirty.save_in_flight(), Some(1));

    send(&mut dirty, Message::CloseRequested);
    assert_eq!(dirty.save_in_flight(), Some(1));

    let snap = dirty.snapshot();
    complete_save_to_disk(&mut dirty, &snap);
    assert!(dirty.exit_requested());
}

#[test]
fn failed_close_flush_prompts_and_retry_cancel_discard_behave_safely() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    storage::save_state(&path, &StoredState::fresh(TODAY, settings_en())).unwrap();

    // Retry path.
    let mut app = boot_loaded(&path);
    mark_dirty_via_edit(&mut app, 0);
    send(&mut app, Message::CloseRequested);
    send(
        &mut app,
        Message::PersistFinished(1, Err("volume offline".to_owned())),
    );
    assert_eq!(app.close_flush_failed(), Some("volume offline"));
    assert!(!app.exit_requested());

    advance_ms(5_000);
    send(&mut app, Message::FrameTick);
    send(&mut app, Message::StartNewTask);
    send(&mut app, Message::ShortcutComplete);
    assert_eq!(app.save_in_flight(), None);
    assert!(app.task_dialog().is_none());
    assert!(!app.exit_requested());

    send(&mut app, Message::RetryCloseSave);
    assert_eq!(app.close_flush_failed(), None);
    assert_eq!(app.save_in_flight(), Some(2));
    let snap = app.snapshot();
    complete_save_to_disk(&mut app, &snap);
    assert!(app.exit_requested());

    // Cancel path via Escape resumes in-memory session without exiting.
    let mut cancel_app = boot_loaded(&path);
    mark_dirty_via_edit(&mut cancel_app, 2);
    send(&mut cancel_app, Message::CloseRequested);
    send(
        &mut cancel_app,
        Message::PersistFinished(1, Err("locked".to_owned())),
    );
    assert!(cancel_app.close_flush_failed().is_some());
    send(&mut cancel_app, Message::Escape);
    assert_eq!(cancel_app.close_flush_failed(), None);
    assert!(!cancel_app.exit_requested());
    advance_ms(3_000);
    send(&mut cancel_app, Message::FrameTick);
    assert!(
        cancel_app.save_in_flight().is_some(),
        "autosave resumes after cancel"
    );

    // Discard path exits without touching the existing on-disk file.
    let mut discard_app = boot_loaded(&path);
    let disk_at_start = fs::read(&path).unwrap();
    mark_dirty_via_edit(&mut discard_app, 3);
    send(&mut discard_app, Message::CloseRequested);
    send(
        &mut discard_app,
        Message::PersistFinished(1, Err("denied".to_owned())),
    );
    assert!(discard_app.close_flush_failed().is_some());
    send(&mut discard_app, Message::DiscardAndExit);
    assert!(discard_app.exit_requested());
    assert!(!discard_app.autosave_allowed());
    assert_eq!(fs::read(&path).unwrap(), disk_at_start);
}
