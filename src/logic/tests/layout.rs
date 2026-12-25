use crate::logic::layout::*;

#[test]
fn layout_tier_switches_at_web_breakpoints() {
    assert_eq!(layout_tier(1440.0), LayoutTier::Desktop);
    assert_eq!(layout_tier(1280.0), LayoutTier::Desktop);
    assert_eq!(layout_tier(1279.99), LayoutTier::Compact);
    assert_eq!(layout_tier(1100.0), LayoutTier::Compact);
    assert_eq!(layout_tier(1024.0), LayoutTier::Compact);
    assert_eq!(layout_tier(1023.99), LayoutTier::Narrow);
    assert_eq!(layout_tier(430.0), LayoutTier::Narrow);
}

#[test]
fn tier_visibility_matches_web_chrome() {
    assert!(sidebar_visible(LayoutTier::Desktop));
    assert!(sidebar_visible(LayoutTier::Compact));
    assert!(!sidebar_visible(LayoutTier::Narrow));
    assert!(inspector_docked(LayoutTier::Desktop));
    assert!(!inspector_docked(LayoutTier::Compact));
    assert!(!inspector_docked(LayoutTier::Narrow));
}

#[test]
fn outer_padding_matches_tailwind_breakpoints() {
    assert_eq!(
        outer_padding(1440.0, false),
        OuterPadding {
            top: 10.0,
            bottom: 10.0,
            left: 0.0,
            right: 10.0,
        }
    );
    assert_eq!(
        outer_padding(1100.0, false),
        OuterPadding {
            top: 10.0,
            bottom: 10.0,
            left: 0.0,
            right: 10.0,
        }
    );
    // A collapsed sidebar occupies no space, so the card is inset on both sides.
    assert_eq!(
        outer_padding(1440.0, true),
        OuterPadding {
            top: 10.0,
            bottom: 10.0,
            left: 10.0,
            right: 10.0,
        }
    );
    assert_eq!(
        outer_padding(1100.0, true),
        OuterPadding {
            top: 10.0,
            bottom: 10.0,
            left: 10.0,
            right: 10.0,
        }
    );
    assert_eq!(
        outer_padding(900.0, false),
        OuterPadding {
            top: 8.0,
            bottom: 8.0,
            left: 8.0,
            right: 8.0,
        }
    );
    assert_eq!(
        outer_padding(900.0, true),
        OuterPadding {
            top: 8.0,
            bottom: 8.0,
            left: 8.0,
            right: 8.0,
        }
    );
    assert_eq!(
        outer_padding(430.0, false),
        OuterPadding {
            top: 0.0,
            bottom: 0.0,
            left: 0.0,
            right: 0.0,
        }
    );
}

#[test]
fn card_chrome_turns_on_at_sm_breakpoint() {
    assert!(card_chrome(640.0));
    assert!(card_chrome(900.0));
    assert!(!card_chrome(639.99));
    assert!(!card_chrome(430.0));
}

#[test]
fn panel_widths_clamp_to_configured_ranges() {
    assert_eq!(clamp_sidebar_width(100), SIDEBAR_MIN_WIDTH);
    assert_eq!(clamp_sidebar_width(260), 260);
    assert_eq!(clamp_sidebar_width(999), SIDEBAR_MAX_WIDTH);
    assert_eq!(clamp_inspector_width(100), INSPECTOR_MIN_WIDTH);
    assert_eq!(clamp_inspector_width(400), 400);
    assert_eq!(clamp_inspector_width(999), INSPECTOR_MAX_WIDTH);
    assert_eq!(effective_sidebar_width(true, 999), 0.0);
    assert_eq!(effective_sidebar_width(false, 260), 260.0);
    assert_eq!(effective_sidebar_width(false, 999), 340.0);
}

#[test]
fn content_panel_width_accounts_for_chrome_sidebar_and_inspector() {
    assert_eq!(content_panel_width(1440.0, false, 224, None), 1204.0);
    assert_eq!(content_panel_width(1440.0, false, 224, Some(336)), 868.0);
    assert_eq!(content_panel_width(1280.0, true, 224, Some(336)), 922.0);
    // Inspector is not docked below the desktop breakpoint.
    assert_eq!(content_panel_width(1100.0, false, 224, Some(336)), 864.0);
    // Narrow tier hides the sidebar and uses 8 px outer padding + 2 px border.
    assert_eq!(content_panel_width(900.0, false, 224, None), 882.0);
    assert_eq!(content_panel_width(430.0, false, 224, None), 430.0);
}

#[test]
fn sidebar_resize_uses_right_edge_delta_and_clamps() {
    assert_eq!(resized_width(ResizeTarget::Sidebar, 224, 100.0, 130.0), 254);
    assert_eq!(resized_width(ResizeTarget::Sidebar, 224, 100.0, 120.0), 244);
    assert_eq!(
        resized_width(ResizeTarget::Sidebar, 224, 100.0, 20.0),
        SIDEBAR_MIN_WIDTH
    );
    assert_eq!(
        resized_width(ResizeTarget::Sidebar, 224, 100.0, 500.0),
        SIDEBAR_MAX_WIDTH
    );
}

#[test]
fn sidebar_handle_tracks_expanded_edge_and_collapsed_card_inset() {
    assert_eq!(sidebar_handle_left(false, 1440.0, 224), 220.0);
    assert_eq!(sidebar_handle_left(false, 1440.0, 999), 336.0);
    // Collapsed: centered on the 10 px card inset so dragging the left edge opens it.
    assert_eq!(sidebar_handle_left(true, 1440.0, 224), 6.0);
    assert_eq!(sidebar_handle_left(true, 1100.0, 224), 6.0);
    assert_eq!(sidebar_handle_left(true, 900.0, 224), 4.0);
    assert_eq!(sidebar_handle_left(true, 430.0, 224), 0.0);
}

#[test]
fn sidebar_overdrag_toggles_only_past_web_threshold() {
    assert_eq!(
        sidebar_overdrag(true, SIDEBAR_COLLAPSED_WIDTH, 100.0, 164.0),
        Some(SidebarOverdrag::Expand)
    );
    assert_eq!(
        sidebar_overdrag(true, SIDEBAR_COLLAPSED_WIDTH, 100.0, 163.9),
        None
    );
    assert_eq!(
        sidebar_overdrag(false, SIDEBAR_MIN_WIDTH, 200.0, 136.0),
        Some(SidebarOverdrag::Collapse)
    );
    assert_eq!(
        sidebar_overdrag(false, SIDEBAR_MIN_WIDTH, 200.0, 136.1),
        None
    );
    // Web only collapses on overdrag when the drag started at minimum width.
    assert_eq!(sidebar_overdrag(false, 224, 200.0, 100.0), None);
}

#[test]
fn inspector_resize_uses_left_edge_delta_and_clamps() {
    assert_eq!(
        resized_width(ResizeTarget::Inspector, 336, 500.0, 480.0),
        356
    );
    assert_eq!(
        resized_width(ResizeTarget::Inspector, 336, 500.0, 520.0),
        316
    );
    assert_eq!(
        resized_width(ResizeTarget::Inspector, 336, 500.0, 900.0),
        INSPECTOR_MIN_WIDTH
    );
    assert_eq!(
        resized_width(ResizeTarget::Inspector, 336, 500.0, 0.0),
        INSPECTOR_MAX_WIDTH
    );
}

#[test]
fn board_widths_follow_web_breakpoints() {
    assert_eq!(board_column_width(1279.0), 258.0);
    assert_eq!(board_card_width(1279.0), 234.0);
    assert_eq!(board_column_width(1280.0), 272.0);
    assert_eq!(board_card_width(1280.0), 248.0);
    assert_eq!(board_rail_padding(639.0), 12.0);
    assert_eq!(board_rail_padding(640.0), 24.0);
    assert_eq!(board_rail_padding(1024.0), 28.0);
}
