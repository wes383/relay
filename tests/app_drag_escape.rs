//! Integration tests driving `RelayApp::update` for unified drag sessions,
//! list working-order previews, IME-aware Escape, and overlay dismissal.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use iced::Point;
use iced::advanced::input_method::Event as ImeEvent;
use iced::theme::Mode;
use tempfile::TempDir;

use relay_desktop::app::{BootConfig, Message, RelayApp, SettingsMenu};
use relay_desktop::logic::clock::Clock;
use relay_desktop::logic::i18n::Locale;
use relay_desktop::logic::layout::ResizeTarget;
use relay_desktop::logic::theme::ThemePreference;
use relay_desktop::logic::workspace_data::ListMeta;
use relay_desktop::storage::{StoredState, UserSettings};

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

fn settings_en() -> UserSettings {
    UserSettings {
        theme: ThemePreference::System,
        locale: Locale::En,
        ..UserSettings::default()
    }
}

fn boot_app(temp: &TempDir, size: (f32, f32)) -> RelayApp {
    let mut state = StoredState::fresh_with_clock(TODAY, settings_en(), test_clock().now_millis());
    while state.data.lists.len() < 4 {
        let index = state.data.lists.len();
        state.data.lists.push(ListMeta {
            id: format!("extra-list-{index}"),
            name: format!("Extra {index}"),
            icon: state.data.lists[0].icon,
        });
    }
    let config = BootConfig {
        storage_path: Some(temp.path().join("state.json")),
        fixed_today: Some(TODAY.to_owned()),
        clock: test_clock(),
        settings_override: Some(settings_en()),
        initial_state: Some(state),
        persist: true,
        window_size: size,
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    };
    let (app, _task) = RelayApp::boot_with(config);
    assert!(app.is_bootstrapped());
    assert!(app.autosave_allowed());
    assert!(app.save_in_flight().is_none());
    app
}

fn send(app: &mut RelayApp, message: Message) {
    let _ = app.update(message);
}

fn domain_list_ids(app: &RelayApp) -> Vec<String> {
    app.data.lists.iter().map(|list| list.id.clone()).collect()
}

fn display_list_ids(app: &RelayApp) -> Vec<String> {
    app.sidebar_display_lists()
        .into_iter()
        .map(|list| list.id.clone())
        .collect()
}

/// Presses `source_index` and crosses the 5 px drag threshold.
fn begin_active_list_drag(app: &mut RelayApp, source_index: usize) -> Vec<String> {
    let initial = domain_list_ids(app);
    let source_id = initial[source_index].clone();
    send(
        app,
        Message::ListRowPressed(source_id, 34.0, Point::new(40.0, 100.0)),
    );
    assert!(app.any_drag_session_active());
    assert!(!app.list_drag_active());
    send(app, Message::PointerDragMoved(Point::new(40.0, 120.0)));
    assert!(app.list_drag_active(), "20 px move must cross threshold");
    initial
}

#[test]
fn list_preview_keeps_working_order_separate_from_domain_and_autosave() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));
    let initial = domain_list_ids(&app);
    let source_id = initial[0].clone();
    let target_id = initial[2].clone();

    // Below threshold: hover reorder must be ignored even on another row.
    send(
        &mut app,
        Message::ListRowPressed(source_id.clone(), 34.0, Point::new(40.0, 100.0)),
    );
    send(&mut app, Message::PointerDragMoved(Point::new(42.0, 100.0)));
    assert!(!app.list_drag_active());
    send(&mut app, Message::ListRowHover(target_id.clone(), true));
    assert_eq!(display_list_ids(&app), initial);

    // Cross threshold and hover reorder: working order changes, domain does not.
    send(&mut app, Message::PointerDragMoved(Point::new(40.0, 120.0)));
    assert!(app.list_drag_active());
    send(&mut app, Message::ListRowHover(target_id, true));
    let working = display_list_ids(&app);
    let mut expected = initial.clone();
    let moved = expected.remove(0);
    expected.insert(1, moved);
    assert_eq!(working, expected);
    assert_eq!(working[0], initial[1]);
    assert_eq!(working[1], source_id);
    assert_eq!(
        domain_list_ids(&app),
        initial,
        "domain untouched in preview"
    );
    let snapshot_ids: Vec<String> = app
        .snapshot()
        .data
        .lists
        .iter()
        .map(|list| list.id.clone())
        .collect();
    assert_eq!(
        snapshot_ids, initial,
        "autosave snapshot holds committed order"
    );

    advance_ms(5_000);
    send(&mut app, Message::FrameTick);
    assert!(app.save_in_flight().is_none());
}

#[test]
fn list_drop_commits_once_and_cancel_never_persists_preview() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));
    let initial = domain_list_ids(&app);

    let _ = begin_active_list_drag(&mut app, 0);
    send(&mut app, Message::ListRowHover(initial[2].clone(), true));
    assert_ne!(display_list_ids(&app), initial);
    send(&mut app, Message::Escape);
    assert!(!app.any_drag_session_active());
    assert_eq!(domain_list_ids(&app), initial);
    assert_eq!(display_list_ids(&app), initial);
    advance_ms(5_000);
    send(&mut app, Message::FrameTick);
    assert!(app.save_in_flight().is_none(), "cancel must not mark dirty");

    let _ = begin_active_list_drag(&mut app, 1);
    send(&mut app, Message::ListRowHover(initial[0].clone(), true));
    assert_ne!(display_list_ids(&app), initial);
    send(&mut app, Message::PointerDragCancelled);
    assert!(!app.any_drag_session_active());
    assert_eq!(domain_list_ids(&app), initial);
    assert_eq!(display_list_ids(&app), initial);

    let _ = begin_active_list_drag(&mut app, 0);
    send(&mut app, Message::ListRowHover(initial[2].clone(), true));
    let working = display_list_ids(&app);
    send(&mut app, Message::PointerDragEnded);
    assert!(!app.any_drag_session_active());
    assert_eq!(domain_list_ids(&app), working);
    assert_eq!(working[0], initial[1]);
    assert_eq!(working[1], initial[0]);
    assert!(
        app.save_in_flight().is_none(),
        "debounce pending right after drop"
    );
    advance_ms(1_000);
    send(&mut app, Message::FrameTick);
    let seq = app.save_in_flight().expect("drop schedules one save");
    send(&mut app, Message::PersistFinished(seq, Ok(())));
    assert!(app.save_in_flight().is_none());
    advance_ms(5_000);
    send(&mut app, Message::FrameTick);
    assert!(
        app.save_in_flight().is_none(),
        "no second dirty save after completion"
    );
}

#[test]
fn drag_sessions_are_mutually_exclusive_and_block_hotkey_dialogs() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));

    let original_width = app.layout.sidebar_width;
    send(&mut app, Message::ResizeStart(ResizeTarget::Sidebar, 200.0));
    assert!(app.is_resizing(ResizeTarget::Sidebar));
    send(
        &mut app,
        Message::PointerDragMoved(Point::new(250.0, 100.0)),
    );
    assert_ne!(app.layout.sidebar_width, original_width);

    let list_id = app.data.lists[0].id.clone();
    send(
        &mut app,
        Message::ListRowPressed(list_id, 34.0, Point::new(30.0, 100.0)),
    );
    assert!(app.is_resizing(ResizeTarget::Sidebar));

    send(&mut app, Message::Escape);
    assert!(!app.any_drag_session_active());
    assert_eq!(app.layout.sidebar_width, original_width);

    // List drag blocks starting a resize and blocks global hotkey actions.
    let _ = begin_active_list_drag(&mut app, 0);
    send(&mut app, Message::ResizeStart(ResizeTarget::Sidebar, 200.0));
    assert!(!app.is_resizing(ResizeTarget::Sidebar));
    send(&mut app, Message::StartNewTask);
    send(&mut app, Message::CommandPaletteOpen);
    assert!(app.task_dialog().is_none());
    assert!(app.command_palette().is_none());
    assert!(
        app.list_drag_active(),
        "blocked hotkeys must not disturb drag"
    );

    send(&mut app, Message::PointerDragEnded);
    assert!(!app.any_drag_session_active());
}

#[test]
fn collapsed_sidebar_left_edge_drag_expands_only_past_threshold() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));
    let stored = app.layout.sidebar_width;

    send(&mut app, Message::ToggleSidebar);
    assert!(app.layout.sidebar_collapsed);

    // A short drag on the left edge keeps the sidebar collapsed and untouched.
    send(&mut app, Message::ResizeStart(ResizeTarget::Sidebar, 6.0));
    assert!(app.is_resizing(ResizeTarget::Sidebar));
    send(&mut app, Message::PointerDragMoved(Point::new(60.0, 300.0)));
    assert!(app.layout.sidebar_collapsed);
    assert_eq!(app.layout.sidebar_width, stored);
    send(&mut app, Message::PointerDragEnded);
    assert!(app.layout.sidebar_collapsed);
    assert_eq!(app.layout.sidebar_width, stored);

    // Dragging the left edge right past 64 px expands with the stored width.
    send(&mut app, Message::ResizeStart(ResizeTarget::Sidebar, 6.0));
    send(&mut app, Message::PointerDragMoved(Point::new(70.0, 300.0)));
    assert!(!app.layout.sidebar_collapsed);
    assert_eq!(app.layout.sidebar_width, stored);
    assert!(!app.any_drag_session_active());

    // Escape during a collapsed drag cancels without touching stored width.
    send(&mut app, Message::ToggleSidebar);
    assert!(app.layout.sidebar_collapsed);
    send(&mut app, Message::ResizeStart(ResizeTarget::Sidebar, 6.0));
    send(&mut app, Message::PointerDragMoved(Point::new(40.0, 300.0)));
    send(&mut app, Message::Escape);
    assert!(!app.any_drag_session_active());
    assert!(app.layout.sidebar_collapsed);
    assert_eq!(app.layout.sidebar_width, stored);
}

#[test]
fn escape_key_respects_widget_capture_except_for_active_drag() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));
    let list_id = app.data.lists[0].id.clone();

    send(&mut app, Message::ToggleListMenu(list_id.clone()));
    assert!(app.list_menu_open().is_some());
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: true,
        },
    );
    assert_eq!(app.list_menu_open(), Some(list_id.as_str()));
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(app.list_menu_open().is_none());

    let _ = begin_active_list_drag(&mut app, 0);
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: true,
        },
    );
    assert!(!app.any_drag_session_active());
}

#[test]
fn ime_preedit_escape_cancels_composition_without_closing_dialog_or_drag() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp, (1440.0, 900.0));

    send(&mut app, Message::NewList);
    assert!(app.list_dialog().is_some());
    assert!(!app.list_dialog_motion().closing);

    send(
        &mut app,
        Message::ImeInput(ImeEvent::Preedit("ni".to_owned(), Some(0..2))),
    );
    advance_ms(20);
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(app.list_dialog().is_some() && !app.list_dialog_motion().closing);

    advance_ms(3_000);
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(!app.list_dialog_motion().closing);

    send(
        &mut app,
        Message::ImeInput(ImeEvent::Preedit(String::new(), None)),
    );
    advance_ms(10);
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(!app.list_dialog_motion().closing);

    advance_ms(200);
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(app.list_dialog_motion().closing);

    let mut drag_app = boot_app(&temp, (1440.0, 900.0));
    let _ = begin_active_list_drag(&mut drag_app, 0);
    send(
        &mut drag_app,
        Message::ImeInput(ImeEvent::Preedit("拼音".to_owned(), Some(0..4))),
    );
    send(
        &mut drag_app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(drag_app.list_drag_active());
    send(&mut drag_app, Message::ImeInput(ImeEvent::Closed));
    advance_ms(200);
    send(
        &mut drag_app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert!(!drag_app.any_drag_session_active());
}

#[test]
fn unified_escape_closes_popups_dialogs_and_palette() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");

    let mut menu_app = boot_app(&temp, (1440.0, 900.0));
    send(
        &mut menu_app,
        Message::SettingsMenuOpen(SettingsMenu::Language),
    );
    assert!(menu_app.settings_menu().is_some());
    send(&mut menu_app, Message::Escape);
    assert!(menu_app.settings_menu().is_none());

    send(&mut menu_app, Message::CalendarUnscheduledToggle);
    assert!(menu_app.calendar_unscheduled_open());
    send(&mut menu_app, Message::Escape);
    assert!(!menu_app.calendar_unscheduled_open());

    send(&mut menu_app, Message::ToggleInspectorMenu);
    assert!(menu_app.inspector().menu_open);
    send(&mut menu_app, Message::Escape);
    assert!(!menu_app.inspector().menu_open);

    let mut dialog_app = boot_app(&temp, (1440.0, 900.0));
    send(&mut dialog_app, Message::StartNewTask);
    assert!(dialog_app.task_dialog().is_some());
    assert!(!dialog_app.task_dialog_motion().closing);
    send(&mut dialog_app, Message::TaskDialogListToggle);
    send(&mut dialog_app, Message::Escape);
    assert!(
        dialog_app.task_dialog().is_some() && !dialog_app.task_dialog_motion().closing,
        "first Escape closes dropdown inside dialog, not dialog itself"
    );
    send(&mut dialog_app, Message::Escape);
    assert!(dialog_app.task_dialog_motion().closing);

    let mut palette_app = boot_app(&temp, (1440.0, 900.0));
    send(&mut palette_app, Message::CommandPaletteOpen);
    assert!(palette_app.command_palette().is_some());
    send(&mut palette_app, Message::Escape);
    assert!(palette_app.command_palette_motion().closing);
}
