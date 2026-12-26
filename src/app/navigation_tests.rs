use std::time::Instant;

use iced::keyboard::key::{NativeCode, Physical};
use iced::keyboard::{Event as KeyEvent, Key, Location, Modifiers, key::Named};
use iced::theme::Mode;
use iced::{Event, event, mouse, window};

use crate::app::shortcuts::shortcut_event;
use crate::app::{BootConfig, Clock, Message, RelayApp};
use crate::logic::startup::{LastVisitedView, StartupView};
use crate::logic::workspace_data::{NavId, ViewMode};
use crate::storage::{StoredState, UserSettings};

const TODAY: &str = "2026-12-25";
const NOW_MS: i64 = 1_767_225_600_000;

fn test_app() -> RelayApp {
    let mut settings = UserSettings::detect_from_languages(&["en-US"]);
    settings.startup_view = StartupView::All;
    settings.default_view_mode = ViewMode::List;
    let state = StoredState::fresh_with_clock(TODAY, settings.clone(), NOW_MS);
    let (app, _) = RelayApp::boot_with(BootConfig {
        storage_path: None,
        fixed_today: Some(TODAY.to_owned()),
        clock: Clock::new(|| NOW_MS, Instant::now),
        settings_override: Some(settings),
        initial_state: Some(state),
        persist: false,
        window_size: (1280.0, 720.0),
        system_mode: Some(Mode::Light),
        system_integration: false,
        open_main_window: false,
    });
    app
}

fn send(app: &mut RelayApp, message: Message) {
    drop(app.update(message));
}

fn key_event(key: Key, modifiers: Modifiers) -> Event {
    Event::Keyboard(KeyEvent::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

#[test]
fn shortcut_events_map_history_keys_and_mouse_side_buttons() {
    let win = window::Id::unique();
    let ignored = event::Status::Ignored;
    let captured = event::Status::Captured;

    assert!(matches!(
        shortcut_event(
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Back)),
            ignored,
            win,
        ),
        Some(Message::NavigateBack)
    ));
    assert!(matches!(
        shortcut_event(
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Forward)),
            ignored,
            win,
        ),
        Some(Message::NavigateForward)
    ));

    let alt_left = key_event(Key::Named(Named::ArrowLeft), Modifiers::ALT);
    assert!(matches!(
        shortcut_event(alt_left.clone(), ignored, win),
        Some(Message::NavigateBack)
    ));
    assert!(shortcut_event(alt_left, captured, win).is_none());
    let alt_right = key_event(Key::Named(Named::ArrowRight), Modifiers::ALT);
    assert!(matches!(
        shortcut_event(alt_right, ignored, win),
        Some(Message::NavigateForward)
    ));

    let plain_left = key_event(Key::Named(Named::ArrowLeft), Modifiers::NONE);
    assert!(matches!(
        shortcut_event(plain_left, ignored, win),
        Some(Message::MenuHorizontal(-1))
    ));
    let logo_bracket = key_event(Key::Character("[".into()), Modifiers::LOGO);
    assert!(matches!(
        shortcut_event(logo_bracket, ignored, win),
        Some(Message::NavigateBack)
    ));
    let logo_close = key_event(Key::Character("]".into()), Modifiers::LOGO);
    assert!(matches!(
        shortcut_event(logo_close, ignored, win),
        Some(Message::NavigateForward)
    ));
    let shifted_quote = key_event(
        Key::Character("{".into()),
        Modifiers::LOGO | Modifiers::SHIFT,
    );
    assert!(shortcut_event(shifted_quote, ignored, win).is_none());
    let plain_c = key_event(Key::Character("c".into()), Modifiers::NONE);
    assert!(matches!(
        shortcut_event(plain_c, ignored, win),
        Some(Message::MenuTypeahead('c'))
    ));
}

#[test]
fn boot_starts_with_single_history_entry() {
    let app = test_app();
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert!(!app.can_navigate_back());
    assert!(!app.can_navigate_forward());
}

#[test]
fn selecting_nav_and_lists_records_history_and_back_forward_restore_destinations() {
    let mut app = test_app();
    send(&mut app, Message::SelectList("life".to_owned()));
    send(&mut app, Message::SelectNav(NavId::Today));
    assert!(app.can_navigate_back());
    assert!(!app.can_navigate_forward());

    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), Some("life"));
    assert_eq!(app.last_visited.list_id.as_deref(), Some("life"));
    assert!(app.can_navigate_back());
    assert!(app.can_navigate_forward());

    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert!(!app.can_navigate_back());

    send(&mut app, Message::NavigateForward);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), Some("life"));
    send(&mut app, Message::NavigateForward);
    assert_eq!(app.active_nav(), NavId::Today);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.last_visited.nav, NavId::Today);
    assert!(!app.can_navigate_forward());
}

#[test]
fn new_navigation_after_back_truncates_forward_history() {
    let mut app = test_app();
    send(&mut app, Message::SelectList("life".to_owned()));
    send(&mut app, Message::SelectNav(NavId::Today));
    send(&mut app, Message::NavigateBack);
    assert!(app.can_navigate_forward());

    send(&mut app, Message::SelectNav(NavId::Completed));
    assert!(!app.can_navigate_forward());
    assert_eq!(app.active_nav(), NavId::Completed);
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_list_id(), Some("life"));
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.active_nav(), NavId::MyTasks);
}

#[test]
fn history_shortcuts_are_blocked_while_overlay_is_open() {
    let mut app = test_app();
    send(&mut app, Message::SelectNav(NavId::Today));
    assert!(app.can_navigate_back());

    send(&mut app, Message::CommandPaletteOpen);
    assert!(app.command_palette.is_some());
    assert!(!app.can_navigate_back());
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::Today);

    send(&mut app, Message::CommandPaletteClose);
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        send(&mut app, Message::FrameTick);
    }
    assert!(app.command_palette.is_none());
    assert!(app.can_navigate_back());
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
}

#[test]
fn context_menu_keeps_history_controls_enabled_and_navigating_dismisses_it() {
    let mut app = test_app();
    send(&mut app, Message::SelectNav(NavId::Today));
    let task_id = app.data.tasks.first().expect("seed task").id.clone();
    send(
        &mut app,
        Message::ContextMenuOpenTask {
            task_id,
            position: iced::Point::new(10.0, 10.0),
        },
    );
    assert!(app.context_menu.is_some());
    assert!(app.can_navigate_back());

    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        send(&mut app, Message::FrameTick);
    }
    assert!(app.context_menu.is_none());
}

#[test]
fn deleting_a_list_prunes_history_and_current_list_falls_back_to_all() {
    let mut app = test_app();
    send(&mut app, Message::SelectList("life".to_owned()));
    send(&mut app, Message::SelectNav(NavId::Today));
    send(&mut app, Message::SelectList("life".to_owned()));
    assert_eq!(app.active_list_id(), Some("life"));

    app.pending_delete_list = Some("life".to_owned());
    app.perform_delete_list();
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert_eq!(app.last_visited, LastVisitedView::default());
    assert!(!app.can_navigate_forward());
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::Today);
    assert_eq!(app.active_list_id(), None);
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert!(!app.can_navigate_back());
}

#[test]
fn deleting_a_non_current_list_keeps_current_entry_and_cursor() {
    let mut app = test_app();
    send(&mut app, Message::SelectList("life".to_owned()));
    send(&mut app, Message::SelectNav(NavId::Today));
    send(&mut app, Message::SelectNav(NavId::Completed));

    app.pending_delete_list = Some("life".to_owned());
    app.perform_delete_list();
    assert_eq!(app.active_nav(), NavId::Completed);
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::Today);
    send(&mut app, Message::NavigateBack);
    assert_eq!(app.active_nav(), NavId::MyTasks);
    assert_eq!(app.active_list_id(), None);
    assert!(!app.can_navigate_back());
    send(&mut app, Message::NavigateForward);
    assert_eq!(app.active_nav(), NavId::Today);
    send(&mut app, Message::NavigateForward);
    assert_eq!(app.active_nav(), NavId::Completed);
}
