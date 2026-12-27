//! Integration tests for async boot, load-failure recovery, clock and input gates.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use iced::theme::Mode;
use tempfile::TempDir;

use relay_desktop::app::{BootConfig, Message, RelayApp};
use relay_desktop::logic::clock::Clock;
use relay_desktop::logic::i18n::Locale;
use relay_desktop::logic::theme::ThemePreference;
use relay_desktop::storage::{
    self, LoadFailure, LoadFailureKind, LoadOutcome, LoadStatus, StoredState, UserSettings,
};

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

fn test_clock() -> Clock {
    Clock::new(
        || BASE_WALL_MS + CLOCK_OFFSET_MS.load(Ordering::Relaxed),
        || {
            CLOCK_BASE_INSTANT.get_or_init(Instant::now).to_owned()
                + Duration::from_millis(CLOCK_OFFSET_MS.load(Ordering::Relaxed) as u64)
        },
    )
}

fn settings_en() -> UserSettings {
    UserSettings {
        theme: ThemePreference::System,
        locale: Locale::En,
        ..UserSettings::default()
    }
}

fn boot_async(path: &Path) -> RelayApp {
    let config = BootConfig {
        storage_path: Some(path.to_path_buf()),
        fixed_today: Some(TODAY.to_owned()),
        clock: test_clock(),
        settings_override: Some(settings_en()),
        persist: true,
        system_mode: Some(Mode::Dark),
        ..BootConfig::default()
    };
    let (app, _boot_task) = RelayApp::boot_with(config);
    app
}

fn send(app: &mut RelayApp, message: Message) {
    let _ = app.update(message);
}

#[test]
fn pinned_system_mode_and_fixed_today_apply_before_first_frame() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut app = boot_async(&path);
    assert_eq!(app.system_mode, Mode::Dark);
    assert!(app.is_dark(), "dark OS theme is applied on first frame");

    // While boot is pending, workspace mutations from global shortcuts are gated.
    send(&mut app, Message::StartNewTask);
    send(&mut app, Message::CommandPaletteOpen);
    assert!(app.task_dialog().is_none());
    assert!(app.command_palette().is_none());
}

#[test]
fn in_memory_boot_with_fixed_today_respects_clock_on_task_toggle() {
    let _guard = lock_clock();
    let config = BootConfig {
        storage_path: None,
        persist: false,
        fixed_today: Some(TODAY.to_owned()),
        clock: test_clock(),
        settings_override: Some(settings_en()),
        system_mode: Some(Mode::Light),
        window_size: (1440.0, 900.0),
        ..BootConfig::default()
    };
    let (mut app, _task) = RelayApp::boot_with(config);
    assert!(app.is_bootstrapped());
    assert!(!app.autosave_allowed());
    assert!(!app.is_dark());
    assert_eq!(app.today, TODAY);

    let target = app.data.tasks[0].id.clone();
    let was_done = app.data.tasks[0].done;
    let expected_ms = test_clock().now_millis();
    send(&mut app, Message::ToggleTask(target.clone()));
    let toggled = app.data.tasks.iter().find(|t| t.id == target).unwrap();
    assert_eq!(toggled.done, !was_done);
    assert_eq!(
        toggled.completed_at,
        if !was_done { Some(expected_ms) } else { None }
    );

    // Fixed date survives explicit refresh and midnight timer messages.
    send(&mut app, Message::RefreshToday);
    assert_eq!(app.today, TODAY);

    // Save ticks never write in pure in-memory mode.
    CLOCK_OFFSET_MS.fetch_add(5_000, Ordering::Relaxed);
    send(&mut app, Message::FrameTick);
    assert_eq!(app.save_in_flight(), None);
    assert!(!app.exit_requested());

    // Close in memory-only mode exits directly.
    send(&mut app, Message::CloseRequested);
    assert!(app.exit_requested());
}

#[test]
fn corrupt_file_enters_recovery_and_never_overwrites_original() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let original = b"{ definitely not valid json ";
    fs::write(&path, original).unwrap();

    let mut app = boot_async(&path);
    assert!(!app.is_bootstrapped());
    let outcome = storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    send(&mut app, Message::InitialStateLoaded(Box::new(outcome)));

    assert!(app.is_bootstrapped());
    let recovery = app.recovery().expect("recovery state expected");
    assert_eq!(recovery.failure.kind, LoadFailureKind::CorruptFile);
    assert!(!app.autosave_allowed());
    assert_eq!(app.save_error(), None);

    CLOCK_OFFSET_MS.fetch_add(30_000, Ordering::Relaxed);
    for _ in 0..20 {
        send(&mut app, Message::FrameTick);
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(app.save_in_flight(), None);

    // Global shortcuts and modal opens are blocked behind the recovery screen.
    send(&mut app, Message::StartNewTask);
    send(&mut app, Message::CommandPaletteOpen);
    send(&mut app, Message::ShortcutComplete);
    assert!(app.task_dialog().is_none());
    assert!(app.command_palette().is_none());

    // Closing from recovery never writes the placeholder state to disk.
    send(&mut app, Message::CloseRequested);
    assert!(app.exit_requested());
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn read_failed_recovery_retries_when_lock_clears() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut stored = StoredState::fresh(TODAY, settings_en());
    stored.data.tasks[0].title = "Persisted after lock release".to_owned();
    storage::save_state(&path, &stored).unwrap();

    let mut app = boot_async(&path);
    // Simulate a transient OS read failure from the async boot task.
    let failure_outcome = LoadOutcome {
        state: StoredState::fresh(TODAY, settings_en()),
        status: LoadStatus::LoadFailed(LoadFailure {
            kind: LoadFailureKind::ReadFailed,
            detail: "os error: sharing violation".to_owned(),
            backup_available: false,
        }),
        backup_state: None,
        needs_writeback: false,
    };
    send(
        &mut app,
        Message::InitialStateLoaded(Box::new(failure_outcome)),
    );
    assert_eq!(
        app.recovery().map(|r| &r.failure.kind),
        Some(&LoadFailureKind::ReadFailed)
    );

    send(&mut app, Message::RecoveryRetryLoad);
    assert!(app.recovery().unwrap().busy);
    assert_eq!(app.save_in_flight(), None);

    let outcome = storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    send(&mut app, Message::InitialStateLoaded(Box::new(outcome)));
    assert!(app.recovery().is_none());
    assert!(app.autosave_allowed());
    assert_eq!(app.data.tasks[0].title, "Persisted after lock release");
}

#[test]
fn recovery_export_and_fresh_start_confirmation_and_quarantine() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let corrupt_bytes = b"broken payload, keep me safe";
    fs::write(&path, corrupt_bytes).unwrap();

    let mut app = boot_async(&path);
    let outcome = storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    send(&mut app, Message::InitialStateLoaded(Box::new(outcome)));
    assert!(app.recovery().is_some());

    // Fresh start asks for explicit confirmation first; Escape cancels only it.
    send(&mut app, Message::RecoveryRequestFreshStart);
    assert!(app.recovery().unwrap().confirm_fresh);
    send(&mut app, Message::Escape);
    assert!(!app.recovery().unwrap().confirm_fresh);
    assert!(app.recovery().is_some());
    assert_eq!(fs::read(&path).unwrap(), corrupt_bytes);

    // Export raw file notice flow.
    send(&mut app, Message::RecoveryExportRaw);
    assert!(app.recovery().unwrap().busy);
    let exported = dir.path().join("state.export-test.json");
    send(&mut app, Message::RecoveryRawExported(Ok(exported.clone())));
    let recovery = app.recovery().unwrap();
    assert!(!recovery.busy);
    assert!(recovery.notice.is_some());

    // Failed explicit fresh-start keeps original file and shows action error.
    send(&mut app, Message::RecoveryRequestFreshStart);
    send(
        &mut app,
        Message::RecoveryFreshStarted(Err("quarantine failed".to_owned())),
    );
    let recovery = app.recovery().unwrap();
    assert_eq!(recovery.action_error.as_deref(), Some("quarantine failed"));
    assert!(!recovery.busy);
    assert!(!app.autosave_allowed());

    // Real quarantine + fresh write helper preserves corrupt original as sibling.
    let fresh =
        storage::reset_with_fresh_state(&path, TODAY, settings_en(), test_clock().now_millis())
            .expect("fresh reset should quarantine then write");
    send(&mut app, Message::RecoveryFreshStarted(Ok(fresh)));
    assert!(app.recovery().is_none());
    assert!(app.autosave_allowed());
    assert!(fs::read(&path).unwrap().starts_with(b"{"));

    let siblings: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.starts_with("state.quarantined-"))
        })
        .collect();
    assert_eq!(siblings.len(), 1);
    assert_eq!(fs::read(&siblings[0]).unwrap(), corrupt_bytes);
}

#[test]
fn recovery_restore_backup_recovers_valid_bak_after_corrupt_main() {
    let _guard = lock_clock();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut good = StoredState::fresh(TODAY, settings_en());
    good.data.tasks[0].title = "Backed up title".to_owned();
    storage::save_state(&path, &good).unwrap();
    // Second save rotates a good main into `.bak`, then corrupt main only.
    storage::save_state(&path, &StoredState::fresh(TODAY, settings_en())).unwrap();
    fs::write(&path, b"{ broken now").unwrap();

    let mut app = boot_async(&path);
    let outcome = storage::load_state(Some(&path), TODAY, settings_en(), test_clock().now_millis());
    assert!(outcome.backup_state.is_some(), "backup should be offered");
    let expected_backup = outcome.backup_state.clone().unwrap();
    send(&mut app, Message::InitialStateLoaded(Box::new(outcome)));

    send(&mut app, Message::RecoveryRestoreBackup);
    assert!(app.recovery().unwrap().busy);
    let restored =
        storage::restore_backup_to_main(&path, &expected_backup, TODAY, test_clock().now_millis())
            .unwrap();
    send(&mut app, Message::RecoveryBackupRestored(Ok(restored)));
    assert!(app.recovery().is_none());
    assert_eq!(app.data.tasks, expected_backup.data.tasks);
    assert!(app.autosave_allowed());
}
