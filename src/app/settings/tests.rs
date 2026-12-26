use std::time::Instant;

use iced::theme::Mode;

use crate::app::{BootConfig, Clock, Message, RelayApp, SettingsMenu};
use crate::logic::startup::{LastVisitedView, StartupView};
use crate::logic::workspace_data::{NavId, ViewMode};
use crate::storage::{StoredState, UserSettings};

const TODAY: &str = "2026-12-25";
const NOW_MS: i64 = 1_767_225_600_000;
const MODE_LIGHT: Option<Mode> = Some(Mode::Light);

fn test_app(
    startup: StartupView,
    startup_list_id: Option<&str>,
    default_view_mode: ViewMode,
    last_visited: LastVisitedView,
) -> RelayApp {
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.startup_view = startup;
    settings.startup_list_id = startup_list_id.map(str::to_owned);
    settings.default_view_mode = default_view_mode;
    let mut state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    state.last_visited = last_visited;
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, Instant::now),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: MODE_LIGHT,
        system_integration: false,
        open_main_window: false,
    });
    app
}

fn send(app: &mut RelayApp, message: Message) {
    drop(app.update(message));
}

#[test]
fn default_settings_boot_to_all_tasks_in_list_view() {
    let app = test_app(
        StartupView::All,
        None,
        ViewMode::List,
        LastVisitedView::default(),
    );
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.view_mode, ViewMode::List);
    assert_eq!(
        app.selected_task_id(),
        app.first_view_candidate_id().as_deref()
    );
}

#[test]
fn boot_applies_today_and_default_layout() {
    let app = test_app(
        StartupView::Today,
        None,
        ViewMode::Board,
        LastVisitedView::default(),
    );
    assert_eq!(app.active_nav(), NavId::Today);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.view_mode, ViewMode::Board);
}

#[test]
fn boot_opens_startup_list_with_default_layout_and_falls_back_when_missing() {
    let app = test_app(
        StartupView::List,
        Some("work"),
        ViewMode::Calendar,
        LastVisitedView::default(),
    );
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), Some("work"));
    assert_eq!(app.view_mode, ViewMode::Calendar);

    let fallback = test_app(
        StartupView::List,
        Some("deleted"),
        ViewMode::Board,
        LastVisitedView::default(),
    );
    assert_eq!(fallback.active_nav(), NavId::MyTasks);
    assert_eq!(fallback.active_list_id(), None);
    assert_eq!(fallback.view_mode, ViewMode::Board);
}

#[test]
fn boot_last_visited_restores_list_or_nav_and_handles_deleted_list() {
    let list_last = LastVisitedView {
        nav: NavId::MyTasks,
        list_id: Some("life".to_owned()),
    };
    let list_app = test_app(StartupView::LastVisited, None, ViewMode::Board, list_last);
    assert_eq!(list_app.active_nav(), NavId::MyTasks);
    assert_eq!(list_app.active_list_id(), Some("life"));
    assert_eq!(list_app.view_mode, ViewMode::Board);

    let completed_last = LastVisitedView {
        nav: NavId::Completed,
        list_id: None,
    };
    let completed = test_app(
        StartupView::LastVisited,
        None,
        ViewMode::Board,
        completed_last,
    );
    assert_eq!(completed.active_nav(), NavId::Completed);
    assert_eq!(completed.active_list_id(), None);

    let deleted_last = LastVisitedView {
        nav: NavId::MyTasks,
        list_id: Some("deleted".to_owned()),
    };
    let fallback = test_app(StartupView::LastVisited, None, ViewMode::List, deleted_last);
    assert_eq!(fallback.active_nav(), NavId::MyTasks);
    assert_eq!(fallback.active_list_id(), None);
}

#[test]
fn settings_changes_apply_next_launch_without_switching_current_view() {
    let mut app = test_app(
        StartupView::All,
        None,
        ViewMode::List,
        LastVisitedView::default(),
    );
    let first_list_id = app.data.lists[0].id.clone();
    send(
        &mut app,
        Message::SettingsMenuOpen(SettingsMenu::StartupView),
    );
    send(&mut app, Message::SettingsSetStartupView(StartupView::List));
    assert_eq!(app.settings.startup_view, StartupView::List);
    assert_eq!(
        app.settings.startup_list_id.as_deref(),
        Some(first_list_id.as_str())
    );
    assert_eq!(app.settings_menu(), None);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);

    send(&mut app, Message::SettingsSetStartupList("work".to_owned()));
    assert_eq!(app.settings.startup_list_id.as_deref(), Some("work"));

    send(
        &mut app,
        Message::SettingsSetStartupList("deleted".to_owned()),
    );
    assert_eq!(app.settings.startup_list_id.as_deref(), Some("work"));

    send(
        &mut app,
        Message::SettingsMenuOpen(SettingsMenu::DefaultLayout),
    );
    send(
        &mut app,
        Message::SettingsSetDefaultViewMode(ViewMode::Board),
    );
    assert_eq!(app.settings.default_view_mode, ViewMode::Board);
    assert_eq!(app.settings_menu(), None);
    assert_eq!(app.view_mode, ViewMode::List);
    assert_eq!(app.active_list_id(), None);
}

#[test]
fn navigation_updates_and_persists_last_visited() {
    let mut app = test_app(
        StartupView::All,
        None,
        ViewMode::List,
        LastVisitedView::default(),
    );
    send(&mut app, Message::SelectList("life".to_owned()));
    assert_eq!(app.last_visited.list_id.as_deref(), Some("life"));
    assert_eq!(app.snapshot().last_visited, app.last_visited);

    send(&mut app, Message::SelectNav(NavId::Today));
    assert_eq!(
        app.last_visited,
        LastVisitedView {
            nav: NavId::Today,
            list_id: None
        }
    );
    send(&mut app, Message::SelectNav(NavId::Completed));
    assert_eq!(app.last_visited.nav, NavId::Completed);
}

#[test]
fn deleting_startup_list_resets_preference_to_all() {
    let mut app = test_app(
        StartupView::List,
        Some("life"),
        ViewMode::List,
        LastVisitedView {
            nav: NavId::MyTasks,
            list_id: Some("life".to_owned()),
        },
    );
    assert_eq!(app.active_list_id(), Some("life"));
    app.pending_delete_list = Some("life".to_owned());
    app.perform_delete_list();
    assert_eq!(app.settings.startup_view, StartupView::All);
    assert_eq!(app.settings.startup_list_id, None);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.active_nav(), NavId::MyTasks);
}
