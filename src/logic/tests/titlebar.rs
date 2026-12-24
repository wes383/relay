use crate::logic::i18n::Locale;
use crate::logic::titlebar::{
    TitlebarDragTracker, context_label, shows_wide_search, window_title_for,
};
use crate::logic::workspace_data::NavId;

#[test]
fn wide_search_shows_only_above_narrow_tier() {
    assert!(!shows_wide_search(1023.99));
    assert!(shows_wide_search(1024.0));
}

#[test]
fn context_label_prefers_settings_then_list_then_nav() {
    assert_eq!(
        context_label(true, "设置", Some("工作"), NavId::Today, Locale::Zh),
        "设置"
    );
    assert_eq!(
        context_label(false, "设置", Some("工作"), NavId::Today, Locale::Zh),
        "工作"
    );
    assert_eq!(
        context_label(false, "Settings", None, NavId::MyTasks, Locale::En),
        "All"
    );
    assert_eq!(
        context_label(false, "Settings", None, NavId::Completed, Locale::Zh),
        "已完成"
    );
}

#[test]
fn window_title_combines_context_with_brand() {
    assert_eq!(window_title_for("", "Relay"), "Relay");
    assert_eq!(window_title_for("Relay", "Relay"), "Relay");
    assert_eq!(window_title_for("今天", "Relay"), "今天 — Relay");
}

#[test]
fn stationary_press_release_never_starts_drag() {
    let mut tracker = TitlebarDragTracker::default();
    tracker.press(Some((100.0, 10.0)));
    assert!(!tracker.move_to((102.0, 12.0)));
    assert!(!tracker.move_to((103.0, 13.0)));
    assert!(tracker.is_pressing());
    tracker.release();
    assert!(!tracker.is_pressing());
    assert!(!tracker.move_to((500.0, 300.0)));
}

#[test]
fn press_without_prior_cursor_position_anchors_on_first_move() {
    let mut tracker = TitlebarDragTracker::default();
    tracker.press(None);
    assert!(!tracker.move_to((500.0, 20.0)));
    assert!(!tracker.move_to((503.0, 20.0)));
    assert!(tracker.move_to((506.0, 20.0)));
}

#[test]
fn stationary_double_click_toggles_and_clears_press_state() {
    let mut tracker = TitlebarDragTracker::default();
    tracker.press(Some((100.0, 10.0)));
    tracker.release();
    tracker.press(Some((101.0, 10.0)));
    assert!(tracker.double_click());
    assert!(!tracker.is_pressing());
    assert!(!tracker.move_to((300.0, 10.0)));
    tracker.release();
    assert!(tracker.double_click());
}

#[test]
fn movement_past_threshold_starts_drag_once_and_blocks_double_click() {
    let mut tracker = TitlebarDragTracker::default();
    tracker.press(Some((0.0, 0.0)));
    assert!(!tracker.move_to((3.0, 3.0)));
    assert!(tracker.move_to((6.0, 4.0)));
    assert!(!tracker.move_to((30.0, 40.0)));
    assert!(!tracker.double_click());
    assert!(!tracker.is_pressing());
}
