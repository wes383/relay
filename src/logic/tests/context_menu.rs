use crate::logic::context_menu::{
    BATCH_MENU_HEIGHT, BATCH_MENU_MOVE_OFFSET, BATCH_MENU_PRIORITY_OFFSET,
    BATCH_MENU_REMINDER_OFFSET, CONTEXT_MENU_ANCHOR_GAP, CONTEXT_MENU_MARGIN, LIST_MENU_HEIGHT,
    LIST_MENU_WIDTH, LIST_SUBMENU_KEY, LIST_SUBMENU_WIDTH, MOVE_SUBMENU_OFFSET, MenuPoint,
    PRIORITY_SUBMENU_KEY, PRIORITY_SUBMENU_OFFSET, PRIORITY_SUBMENU_WIDTH, REMINDER_SUBMENU_KEY,
    REMINDER_SUBMENU_OFFSET, SUBMENU_GAP, TASK_MENU_HEIGHT, TASK_MENU_WIDTH,
    batch_submenu_offset_for_key, context_menu_above_right, context_menu_position,
    submenu_position,
};
use crate::logic::titlebar::{TITLEBAR_HEIGHT, workspace_layer_point};

#[test]
fn menu_top_left_lands_on_the_window_cursor() {
    let window = (1200.0, 800.0);
    let layer = (window.0, window.1 - TITLEBAR_HEIGHT);
    let anchor = workspace_layer_point(300.0, 220.0);
    let position = context_menu_position(anchor, (TASK_MENU_WIDTH, TASK_MENU_HEIGHT), layer);
    assert_eq!(position.x, 300.0);
    assert_eq!(position.y + TITLEBAR_HEIGHT, 220.0);
}

#[test]
fn shifted_anchor_still_clamps_to_window_margins() {
    let window = (1200.0, 800.0);
    let layer = (window.0, window.1 - TITLEBAR_HEIGHT);
    let anchor = workspace_layer_point(1150.0, 760.0);
    let position = context_menu_position(anchor, (TASK_MENU_WIDTH, TASK_MENU_HEIGHT), layer);
    assert_eq!(position.x, 1200.0 - TASK_MENU_WIDTH - CONTEXT_MENU_MARGIN);
    assert_eq!(
        position.y + TITLEBAR_HEIGHT,
        800.0 - TASK_MENU_HEIGHT - CONTEXT_MENU_MARGIN
    );
}

#[test]
fn opens_at_cursor_when_there_is_room() {
    let position = context_menu_position(
        (300.0, 220.0),
        (TASK_MENU_WIDTH, TASK_MENU_HEIGHT),
        (1200.0, 800.0),
    );
    assert_eq!(position.x, 300.0);
    assert_eq!(position.y, 220.0);
}

#[test]
fn shifts_left_and_up_near_bottom_right_corner() {
    let position = context_menu_position(
        (1150.0, 760.0),
        (TASK_MENU_WIDTH, TASK_MENU_HEIGHT),
        (1200.0, 800.0),
    );
    assert_eq!(position.x, 1200.0 - TASK_MENU_WIDTH - CONTEXT_MENU_MARGIN);
    assert_eq!(position.y, 800.0 - TASK_MENU_HEIGHT - CONTEXT_MENU_MARGIN);
}

#[test]
fn keeps_margin_on_tiny_viewports() {
    let position = context_menu_position((2.0, 2.0), (196.0, 176.0), (120.0, 100.0));
    assert_eq!(position.x, CONTEXT_MENU_MARGIN);
    assert_eq!(position.y, CONTEXT_MENU_MARGIN);
}

#[test]
fn submenu_opens_to_the_right_aligned_with_trigger() {
    let main = MenuPoint { x: 100.0, y: 80.0 };
    let position = submenu_position(
        main,
        TASK_MENU_WIDTH,
        PRIORITY_SUBMENU_OFFSET,
        (PRIORITY_SUBMENU_WIDTH, 152.0),
        (1200.0, 800.0),
    );
    assert_eq!(position.x, 100.0 + TASK_MENU_WIDTH + SUBMENU_GAP);
    assert_eq!(position.x, 100.0 + TASK_MENU_WIDTH - 5.0);
    assert_eq!(position.y, 80.0 + PRIORITY_SUBMENU_OFFSET);
}

#[test]
fn submenu_overlaps_main_menu_by_border_and_padding() {
    assert_eq!(SUBMENU_GAP, -5.0);
}

#[test]
fn submenu_flips_left_when_right_edge_overflows() {
    let main = MenuPoint { x: 900.0, y: 100.0 };
    let position = submenu_position(
        main,
        TASK_MENU_WIDTH,
        MOVE_SUBMENU_OFFSET,
        (LIST_SUBMENU_WIDTH, 260.0),
        (1200.0, 800.0),
    );
    assert_eq!(position.x, 900.0 - SUBMENU_GAP - LIST_SUBMENU_WIDTH);
    assert_eq!(position.x, 900.0 + 5.0 - LIST_SUBMENU_WIDTH);
    assert_eq!(position.y, 100.0 + MOVE_SUBMENU_OFFSET);
}

#[test]
fn submenu_clamps_vertically_near_bottom() {
    let main = MenuPoint { x: 100.0, y: 620.0 };
    let position = submenu_position(
        main,
        TASK_MENU_WIDTH,
        MOVE_SUBMENU_OFFSET,
        (LIST_SUBMENU_WIDTH, 260.0),
        (1200.0, 800.0),
    );
    assert_eq!(position.y, 800.0 - 260.0 - CONTEXT_MENU_MARGIN);
}

#[test]
fn list_menu_matches_two_items_and_sidebar_width() {
    assert_eq!(LIST_MENU_HEIGHT, 68.0);
    assert_eq!(LIST_MENU_WIDTH, 156.0);
    assert_eq!(TASK_MENU_HEIGHT, 206.0);
    assert_eq!(REMINDER_SUBMENU_OFFSET, PRIORITY_SUBMENU_OFFSET + 30.0);
    assert_eq!(MOVE_SUBMENU_OFFSET, REMINDER_SUBMENU_OFFSET + 30.0);
}

#[test]
fn batch_menu_sits_above_and_right_aligned_to_trigger() {
    let anchor = (640.0, 700.0);
    let position = context_menu_above_right(
        anchor,
        (TASK_MENU_WIDTH, BATCH_MENU_HEIGHT),
        (1200.0, 760.0),
    );
    assert_eq!(position.x, 640.0 - TASK_MENU_WIDTH);
    assert_eq!(
        position.y,
        700.0 - CONTEXT_MENU_ANCHOR_GAP - BATCH_MENU_HEIGHT
    );
    assert_eq!(BATCH_MENU_HEIGHT, 98.0);
}

#[test]
fn batch_menu_above_right_clamps_inside_small_viewports() {
    let position = context_menu_above_right((50.0, 40.0), (196.0, 98.0), (180.0, 100.0));
    assert_eq!(position.x, CONTEXT_MENU_MARGIN);
    assert_eq!(position.y, CONTEXT_MENU_MARGIN);
}

#[test]
fn batch_submenu_keys_point_at_their_three_menu_rows() {
    assert_eq!(BATCH_MENU_PRIORITY_OFFSET, 4.0);
    assert_eq!(BATCH_MENU_REMINDER_OFFSET, 34.0);
    assert_eq!(BATCH_MENU_MOVE_OFFSET, 64.0);
    assert_eq!(
        batch_submenu_offset_for_key(PRIORITY_SUBMENU_KEY),
        BATCH_MENU_PRIORITY_OFFSET
    );
    assert_eq!(
        batch_submenu_offset_for_key(REMINDER_SUBMENU_KEY),
        BATCH_MENU_REMINDER_OFFSET
    );
    assert_eq!(
        batch_submenu_offset_for_key(LIST_SUBMENU_KEY),
        BATCH_MENU_MOVE_OFFSET
    );
}

#[test]
fn submenu_keys_map_to_their_trigger_offsets() {
    use crate::logic::context_menu::{
        LIST_SUBMENU_KEY, PRIORITY_SUBMENU_KEY, REMINDER_SUBMENU_KEY, submenu_offset_for_key,
    };
    assert_eq!(
        submenu_offset_for_key(PRIORITY_SUBMENU_KEY),
        PRIORITY_SUBMENU_OFFSET
    );
    assert_eq!(
        submenu_offset_for_key(REMINDER_SUBMENU_KEY),
        REMINDER_SUBMENU_OFFSET
    );
    assert_eq!(
        submenu_offset_for_key(LIST_SUBMENU_KEY),
        MOVE_SUBMENU_OFFSET
    );
    assert_ne!(PRIORITY_SUBMENU_KEY, LIST_SUBMENU_KEY);
    assert_ne!(REMINDER_SUBMENU_KEY, PRIORITY_SUBMENU_KEY);
    assert_ne!(REMINDER_SUBMENU_KEY, LIST_SUBMENU_KEY);
}
