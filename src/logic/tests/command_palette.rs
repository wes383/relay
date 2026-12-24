use crate::logic::command_palette::{
    PALETTE_EDGE, PALETTE_HEADING_HEIGHT, PALETTE_ITEM_HEIGHT, PALETTE_MAX_LIST_HEIGHT,
    list_scroll_offset, palette_geometry,
};

#[test]
fn geometry_caps_panel_width_on_narrow_windows() {
    let wide = palette_geometry(1280.0, 720.0);
    assert_eq!(wide.width, 460.0);
    assert_eq!(wide.top, 720.0 * 0.25);
    assert_eq!(wide.list_max_height, 320.0);

    let narrow = palette_geometry(420.0, 720.0);
    assert_eq!(narrow.width, 420.0 - PALETTE_EDGE * 2.0);
}

#[test]
fn geometry_shrinks_list_when_window_height_is_small() {
    let geometry = palette_geometry(1000.0, 420.0);
    assert_eq!(geometry.top, 420.0 * 0.25);
    assert!(geometry.list_max_height > 0.0);
    assert!(geometry.list_max_height < PALETTE_MAX_LIST_HEIGHT);
    let bottom = geometry.top + 40.0 + geometry.list_max_height;
    assert!(bottom <= 420.0 - PALETTE_EDGE + 0.001);
}

#[test]
fn scroll_offset_stays_zero_while_selection_is_visible() {
    assert_eq!(list_scroll_offset(320.0, 4, 0, 0.0), 0.0);
    assert_eq!(list_scroll_offset(320.0, 12, 5, 0.0), 0.0);
}

#[test]
fn scroll_offset_follows_selection_past_viewport() {
    let offset = list_scroll_offset(320.0, 12, 10, 0.0);
    let viewport = 320.0 - 8.0;
    let item_bottom = 4.0 + PALETTE_HEADING_HEIGHT + 11.0 * PALETTE_ITEM_HEIGHT;
    assert!(offset > 0.0);
    assert!((offset + viewport) >= item_bottom - 0.001);
}

#[test]
fn scroll_offset_moves_back_up_and_clamps_to_content() {
    let viewport = 320.0 - 8.0;
    let content = 8.0 + PALETTE_HEADING_HEIGHT + 12.0 * PALETTE_ITEM_HEIGHT;
    let max_offset = content - viewport;
    let down = list_scroll_offset(320.0, 12, 11, 0.0);
    let last_bottom = 4.0 + PALETTE_HEADING_HEIGHT + 12.0 * PALETTE_ITEM_HEIGHT;
    assert!(down > 0.0 && down <= max_offset + 0.001);
    assert!(down + viewport >= last_bottom - 0.001);
    assert!((list_scroll_offset(320.0, 12, 11, 999.0) - max_offset).abs() < 0.001);
    assert_eq!(list_scroll_offset(320.0, 12, 0, down), 0.0);
    assert_eq!(list_scroll_offset(320.0, 12, 7, down), 0.0);
    assert_eq!(list_scroll_offset(0.0, 12, 3, 10.0), 0.0);
    assert_eq!(list_scroll_offset(320.0, 0, 0, 10.0), 0.0);
}
