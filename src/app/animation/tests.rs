use super::*;
use crate::logic::animation::{
    Curve, GROUP_REVEAL_DURATION, MENU_CLOSE_DURATION, OVERLAY_CLOSE_DURATION, OVERLAY_DURATION,
    PANEL_CLOSE_DURATION, PANEL_DURATION,
};
use std::time::{Duration, Instant};

#[test]
fn overlay_transition_opens_and_closes_with_distinct_durations() {
    let start = Instant::now();
    let mut transition = Transition::new(0.0);
    transition.sync(1.0, start, OVERLAY_DURATION, Curve::Overlay);
    assert!(transition.is_animating());
    transition.advance(start + OVERLAY_DURATION / 2);
    assert!(transition.value > 0.0 && transition.value < 1.0);
    transition.advance(start + OVERLAY_DURATION);
    assert_eq!(transition.value, 1.0);
    assert!(!transition.is_animating());

    let close_start = start + OVERLAY_DURATION * 2;
    transition.sync(0.0, close_start, OVERLAY_CLOSE_DURATION, Curve::Overlay);
    assert!(transition.is_animating());
    transition.advance(close_start + OVERLAY_CLOSE_DURATION / 2);
    assert!(transition.value > 0.0 && transition.value < 1.0);
    transition.advance(close_start + OVERLAY_CLOSE_DURATION);
    assert_eq!(transition.value, 0.0);
    assert!(!transition.is_animating());
}

fn closed_overlays() -> [(OverlayKind, bool); 8] {
    [
        (OverlayKind::ListDialog, false),
        (OverlayKind::DeleteListDialog, false),
        (OverlayKind::TaskDialog, false),
        (OverlayKind::DeleteTaskDialog, false),
        (OverlayKind::CommandPalette, false),
        (OverlayKind::QuickAdd, false),
        (OverlayKind::ImportDialog, false),
        (OverlayKind::BatchDeleteDialog, false),
    ]
}

#[test]
fn side_panels_animate_open_and_close_with_distinct_durations() {
    let start = Instant::now();
    let mut state = AnimationState::new(true, true);
    state.sync(
        AnimationInputs {
            mobile_open: false,
            task_open: false,
            lists_collapsed: false,
            sidebar_open: false,
            inspector_open: false,
            selected_task: None,
            previous_task: None,
            calendar_day: None,
            was_sheet_open: false,
            overlays: closed_overlays(),
        },
        start,
    );
    assert!(state.sidebar_panel.is_animating());
    assert!(state.inspector_panel.is_animating());
    assert_eq!(state.sidebar_panel.duration, PANEL_CLOSE_DURATION);
    assert_eq!(state.inspector_panel.duration, PANEL_CLOSE_DURATION);

    let reopen = start + PANEL_CLOSE_DURATION;
    state.sync(
        AnimationInputs {
            mobile_open: false,
            task_open: false,
            lists_collapsed: false,
            sidebar_open: true,
            inspector_open: true,
            selected_task: Some("task-1"),
            previous_task: None,
            calendar_day: None,
            was_sheet_open: false,
            overlays: closed_overlays(),
        },
        reopen,
    );
    assert!(state.sidebar_panel.is_animating());
    assert!(state.inspector_panel.is_animating());
    assert_eq!(state.sidebar_panel.duration, PANEL_DURATION);
    assert_eq!(state.inspector_panel.duration, PANEL_DURATION);
}

#[test]
fn inspector_snapshot_stays_while_closing_and_clears_when_settled() {
    let start = Instant::now();
    let mut state = AnimationState::new(true, true);
    state.sync(
        AnimationInputs {
            mobile_open: false,
            task_open: false,
            lists_collapsed: false,
            sidebar_open: true,
            inspector_open: true,
            selected_task: Some("task-1"),
            previous_task: None,
            calendar_day: None,
            was_sheet_open: false,
            overlays: closed_overlays(),
        },
        start,
    );
    assert_eq!(state.inspector_task_id(), Some("task-1"));

    let close_start = start + Duration::from_millis(1);
    state.sync(
        AnimationInputs {
            mobile_open: false,
            task_open: false,
            lists_collapsed: false,
            sidebar_open: true,
            inspector_open: false,
            selected_task: None,
            previous_task: None,
            calendar_day: None,
            was_sheet_open: false,
            overlays: closed_overlays(),
        },
        close_start,
    );
    assert!(state.inspector_panel.is_animating());
    assert_eq!(state.inspector_task_id(), Some("task-1"));

    state.sync(
        AnimationInputs {
            mobile_open: false,
            task_open: false,
            lists_collapsed: false,
            sidebar_open: true,
            inspector_open: false,
            selected_task: None,
            previous_task: None,
            calendar_day: None,
            was_sheet_open: false,
            overlays: closed_overlays(),
        },
        close_start + PANEL_CLOSE_DURATION,
    );
    assert_eq!(state.inspector_panel_progress(), 0.0);
    assert_eq!(state.inspector_task_id(), None);
}

#[test]
fn context_menu_close_deadline_only_expires_while_still_closing() {
    let start = Instant::now();
    let mut state = AnimationState::new(true, true);
    state.start_context_menu_close(start);
    assert!(!state.sync_context_menu_deadline(true, start));
    assert!(state.is_animating());
    assert!(
        !state.sync_context_menu_deadline(
            true,
            start + MENU_CLOSE_DURATION - Duration::from_millis(1)
        )
    );
    assert!(state.sync_context_menu_deadline(true, start + MENU_CLOSE_DURATION));
    assert!(state.context_menu_close_deadline.is_none());

    state.start_context_menu_close(start);
    assert!(!state.sync_context_menu_deadline(
        false,
        start + MENU_CLOSE_DURATION + Duration::from_millis(1)
    ));
    assert!(state.context_menu_close_deadline.is_none());
}

#[test]
fn idle_sync_skips_work_once_inputs_match_settled_state() {
    let start = Instant::now();
    let later = start + Duration::from_millis(50);
    let mut state = AnimationState::new(true, true);
    let inputs = || AnimationInputs {
        mobile_open: false,
        task_open: false,
        lists_collapsed: false,
        sidebar_open: true,
        inspector_open: true,
        selected_task: None,
        previous_task: None,
        calendar_day: None,
        was_sheet_open: false,
        overlays: closed_overlays(),
    };
    assert!(state.is_idle(&inputs(), later));
    assert!(state.sync(inputs(), later).is_empty());

    let mut opened = closed_overlays();
    opened[4] = (OverlayKind::CommandPalette, true);
    let mut opening = inputs();
    opening.overlays = opened;
    assert!(!state.is_idle(&opening, later));
    state.sync(opening, later);
    assert!(state.overlays[OverlayKind::CommandPalette.index()].is_animating());
}

#[test]
fn group_reveal_transitions_animate_reverse_and_settle() {
    let start = Instant::now();
    let mut state = AnimationState::new(true, true);
    assert_eq!(state.group_reveal_value("g"), None);

    state.set_group_reveal("g", true, false, start);
    assert_eq!(state.group_reveal_value("g"), Some(1.0));
    assert!(state.is_animating());

    let mid = start + Duration::from_millis(60);
    state.set_group_reveal("g", false, false, mid);
    let mid_value = state.group_reveal_value("g").unwrap();
    assert!(mid_value < 1.0 && mid_value > 0.0);

    let reverse_at = start + Duration::from_millis(80);
    state.set_group_reveal("g", false, true, reverse_at);
    state.advance_group_reveals(reverse_at + Duration::from_millis(16));
    let reversing = state.group_reveal_value("g").unwrap();
    assert!(reversing > 0.0 && reversing < 1.0);

    state.advance_group_reveals(reverse_at + GROUP_REVEAL_DURATION);
    assert_eq!(state.group_reveal_value("g"), Some(1.0));
    assert!(!state.is_animating());

    state.set_group_reveal_instant("g", false);
    assert_eq!(state.group_reveal_value("g"), Some(0.0));
    state.clear_group_reveals();
    assert_eq!(state.group_reveal_value("g"), None);
}
