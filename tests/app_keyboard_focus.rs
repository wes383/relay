//! Integration tests driving `RelayApp::update` for keyboard menu navigation,
//! modal focus isolation, sidebar focus-visible ring, and typeahead guards.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use iced::Point;
use iced::theme::Mode;
use tempfile::TempDir;

use relay_desktop::app::{
    BootConfig, MenuScope, Message, RelayApp, SettingsMenu, SidebarFocusTarget, ToolbarMenu,
};
use relay_desktop::logic::clock::Clock;
use relay_desktop::logic::i18n::Locale;
use relay_desktop::logic::theme::ThemePreference;
use relay_desktop::logic::workspace_data::NavId;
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

fn boot_app(temp: &TempDir) -> RelayApp {
    let state = StoredState::fresh_with_clock(TODAY, settings_en(), test_clock().now_millis());
    let config = BootConfig {
        storage_path: Some(temp.path().join("state.json")),
        fixed_today: Some(TODAY.to_owned()),
        clock: test_clock(),
        settings_override: Some(settings_en()),
        initial_state: Some(state),
        persist: true,
        window_size: (1440.0, 900.0),
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    };
    let (app, _task) = RelayApp::boot_with(config);
    assert!(app.is_bootstrapped());
    app
}

fn send(app: &mut RelayApp, message: Message) {
    let _ = app.update(message);
}

fn open_task_menu(app: &mut RelayApp) -> String {
    let task_id = app.data.tasks[0].id.clone();
    send(
        app,
        Message::ContextMenuOpenTask {
            task_id: task_id.clone(),
            position: Point::new(120.0, 120.0),
        },
    );
    assert!(app.context_menu().is_some());
    task_id
}

#[test]
fn context_main_roving_skips_separators_and_arrows_manage_submenus() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp);
    open_task_menu(&mut app);

    // Mouse-opened menu starts with no keyboard highlight.
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), None);

    // [0 Toggle, 1 Edit, 2 Sep, 3 Priority, 4 Reminder, 5 Move, 6 Sep, 7 Delete]
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(0));
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(1));
    send(&mut app, Message::MenuMove(1));
    assert_eq!(
        app.menu_highlight(MenuScope::ContextMain),
        Some(3),
        "separator at row 2 must be skipped"
    );

    // ArrowRight opens priority submenu and preserves main highlight.
    send(&mut app, Message::MenuHorizontal(1));
    let submenu = app.context_menu().and_then(|state| state.open_submenu);
    assert_eq!(
        submenu,
        Some(relay_desktop::app::ContextSubmenuKind::Priority)
    );
    let sub_highlight = app.menu_highlight(MenuScope::ContextSubmenu);
    assert!(sub_highlight.is_some_and(|row| row >= 1), "header skipped");
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(3));

    // ArrowLeft returns to main menu at the same trigger.
    send(&mut app, Message::MenuHorizontal(-1));
    assert!(
        app.context_menu()
            .and_then(|state| state.open_submenu)
            .is_none()
    );
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(3));

    // Enter on a trigger opens its submenu rather than executing an unrelated action.
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(4));
    send(&mut app, Message::MenuActivate);
    let submenu = app.context_menu().and_then(|state| state.open_submenu);
    assert_eq!(
        submenu,
        Some(relay_desktop::app::ContextSubmenuKind::Reminder)
    );
    send(&mut app, Message::MenuHorizontal(-1));

    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(5));
    send(&mut app, Message::MenuActivate);
    let submenu = app.context_menu().and_then(|state| state.open_submenu);
    assert_eq!(
        submenu,
        Some(relay_desktop::app::ContextSubmenuKind::MoveToList)
    );
    send(&mut app, Message::MenuHorizontal(-1));

    // Remaining roving skips separator at row 6 and wraps after Delete.
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(7));
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(0));
    send(&mut app, Message::MenuMove(-1));
    assert_eq!(app.menu_highlight(MenuScope::ContextMain), Some(7));
}

#[test]
fn list_and_toolbar_menus_rove_and_keep_ui_entries_aligned() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp);
    let list_id = app.data.lists[0].id.clone();

    send(&mut app, Message::ToggleListMenu(list_id.clone()));
    assert_eq!(app.list_menu_open(), Some(list_id.as_str()));
    assert_eq!(app.menu_highlight(MenuScope::ListMenu), None);
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ListMenu), Some(0));
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ListMenu), Some(1));
    send(&mut app, Message::MenuMove(1));
    assert_eq!(app.menu_highlight(MenuScope::ListMenu), Some(0));

    // Escape dismisses the list menu first without touching sidebar focus.
    send(
        &mut app,
        Message::EscapeKey {
            widget_handled: false,
        },
    );
    assert_eq!(app.list_menu_open(), None);

    send(&mut app, Message::ToggleToolbarMenu(ToolbarMenu::Sort));
    assert_eq!(app.toolbar_menu(), Some(ToolbarMenu::Sort));
    send(&mut app, Message::MenuMove(1));
    let first = app
        .menu_highlight(MenuScope::ToolbarSort)
        .expect("highlight");
    send(&mut app, Message::MenuMove(-1));
    let wrapped = app.menu_highlight(MenuScope::ToolbarSort).expect("wrap");
    assert_ne!(first, wrapped);

    // Typing 'c' inside an open toolbar menu runs typeahead, not quick add.
    send(&mut app, Message::MenuTypeahead('c'));
    assert!(app.quick_add().is_none());
    assert!(app.task_dialog().is_none());
    assert_eq!(app.toolbar_menu(), Some(ToolbarMenu::Sort));
}

#[test]
fn settings_select_roving_moves_modulo_and_closes_on_selection() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp);
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsMenuOpen(SettingsMenu::Theme));
    assert_eq!(app.settings_menu(), Some(SettingsMenu::Theme));

    send(&mut app, Message::MenuMove(1));
    let first = app
        .menu_highlight(MenuScope::SettingsSelect(SettingsMenu::Theme))
        .expect("highlight");
    send(&mut app, Message::MenuMove(1));
    let second = app
        .menu_highlight(MenuScope::SettingsSelect(SettingsMenu::Theme))
        .expect("highlight");
    assert_eq!(second, (first + 1) % 3);

    // Executing the canonical option message closes the select menu.
    send(&mut app, Message::SettingsSetTheme(ThemePreference::Dark));
    assert_eq!(app.settings_menu(), None);
}

#[test]
fn c_typeahead_opens_quick_add_only_outside_menus_and_modals() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");

    let mut idle_app = boot_app(&temp);
    send(&mut idle_app, Message::MenuTypeahead('c'));
    assert!(idle_app.quick_add().is_some(), "idle 'c' opens quick add");
    assert!(idle_app.task_dialog().is_none());

    let mut modal_app = boot_app(&temp);
    send(&mut modal_app, Message::StartNewTask);
    assert!(modal_app.task_dialog().is_some());
    assert_eq!(modal_app.list_menu_open(), None);
    send(&mut modal_app, Message::MenuTypeahead('c'));
    assert!(modal_app.quick_add().is_none());
    send(&mut modal_app, Message::MenuContext);
    assert_eq!(
        modal_app.list_menu_open(),
        None,
        "modal blocks context menu"
    );
    send(&mut modal_app, Message::MenuMove(1));
    assert_eq!(modal_app.menu_highlight(MenuScope::ListMenu), None);

    let mut palette_app = boot_app(&temp);
    send(&mut palette_app, Message::CommandPaletteOpen);
    assert!(palette_app.command_palette().is_some());
    send(&mut palette_app, Message::MenuTypeahead('c'));
    assert!(palette_app.quick_add().is_none());
    assert!(palette_app.task_dialog().is_none());
}

#[test]
fn command_palette_menu_move_reuses_palette_selection() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp);
    send(&mut app, Message::CommandPaletteOpen);
    let initial = app.command_palette().expect("palette open").selected;
    send(&mut app, Message::MenuMove(1));
    let next = app.command_palette().expect("palette open").selected;
    assert_ne!(next, initial, "MenuMove delegates to palette selection");
    send(&mut app, Message::MenuMove(-1));
    assert_eq!(
        app.command_palette().expect("palette open").selected,
        initial
    );

    // Tab in palette traps into the palette input ring (no sidebar focus).
    send(&mut app, Message::FocusCycle { backwards: false });
    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Today)),
        "modal palette must not hand Tab to sidebar"
    );
}

#[test]
fn sidebar_tab_focus_ring_navigation_context_key_and_escape_exit() {
    let _guard = lock_clock();
    let temp = TempDir::new().expect("temp dir");
    let mut app = boot_app(&temp);

    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Today)),
        "no focus ring before keyboard input"
    );
    send(&mut app, Message::FocusCycle { backwards: false });
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Today)));

    send(&mut app, Message::MenuMove(1));
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::MyTasks)));
    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Today)),
        "focus ring only marks the current target"
    );

    // Pointer modality exits keyboard focus ring; arrows outside the ring do not enter it.
    send(&mut app, Message::InputModalityChanged(false));
    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::MyTasks)),
        "mouse input must hide focus-visible outline"
    );
    send(&mut app, Message::MenuMove(1));
    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Completed)),
        "arrow keys outside keyboard focus do not hijack pointer focus"
    );

    // Tab re-enters at Today, then walks Today -> MyTasks -> Completed -> first list.
    let display_ids: Vec<String> = app
        .sidebar_display_lists()
        .into_iter()
        .map(|list| list.id.clone())
        .collect();
    let first_list = display_ids[0].clone();
    send(&mut app, Message::FocusCycle { backwards: false });
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Today)));
    send(&mut app, Message::MenuMove(1));
    send(&mut app, Message::MenuMove(1));
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::Nav(NavId::Completed)));
    send(&mut app, Message::MenuMove(1));
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::List(first_list.clone())));
    send(&mut app, Message::MenuContext);
    assert_eq!(app.list_menu_open(), Some(first_list.as_str()));

    // First Escape closes list menu, second Escape leaves sidebar focus mode.
    send(&mut app, Message::Escape);
    assert_eq!(app.list_menu_open(), None);
    send(&mut app, Message::Escape);
    assert!(
        !app.sidebar_focus_visible(&SidebarFocusTarget::List(first_list)),
        "Escape without open popup exits sidebar keyboard focus"
    );

    // Shift+Tab (backwards from none) enters from the tail of the sidebar ring.
    send(&mut app, Message::FocusCycle { backwards: true });
    let last_list = display_ids.last().expect("seed lists").clone();
    assert!(app.sidebar_focus_visible(&SidebarFocusTarget::List(last_list)));
}
