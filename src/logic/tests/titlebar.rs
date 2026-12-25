use crate::logic::drag::{Point2, clamp_preview_origin};
use crate::logic::i18n::Locale;
use crate::logic::titlebar::{
    TITLEBAR_HEIGHT, TitlebarDragTracker, context_label, window_title_for, workspace_layer_height,
    workspace_layer_point,
};
use crate::logic::workspace_data::NavId;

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
fn workspace_layer_point_shifts_below_the_title_bar() {
    assert_eq!(
        workspace_layer_point(300.0, 220.0),
        (300.0, 220.0 - TITLEBAR_HEIGHT)
    );
    assert_eq!(workspace_layer_height(800.0), 800.0 - TITLEBAR_HEIGHT);
    assert_eq!(workspace_layer_height(20.0), 0.0);
}

#[test]
fn drag_preview_card_tracks_the_window_cursor() {
    let window = (1200.0, 800.0);
    let cursor = (400.0, 300.0);
    let offset = (60.0, 12.0);
    let margins = (32.0, 16.0);
    let (layer_x, layer_y) = workspace_layer_point(cursor.0, cursor.1);
    let origin = clamp_preview_origin(
        Point2::new(
            layer_x - offset.0 - margins.0,
            layer_y - offset.1 - margins.1,
        ),
        Point2::new(274.0, 117.0),
        Point2::new(window.0, workspace_layer_height(window.1)),
    );
    assert_eq!(origin.x + margins.0, 400.0 - 60.0);
    assert_eq!(TITLEBAR_HEIGHT + origin.y + margins.1, 300.0 - 12.0);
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
