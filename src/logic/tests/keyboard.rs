use super::super::keyboard::{
    TYPEAHEAD_RESET_MS, move_enabled, next_ring_index, next_typeahead_buffer, typeahead_index,
};

#[test]
fn roving_skips_non_enabled_and_wraps_both_directions() {
    // [Edit, Sep, Move, Delete] -> enabled indices 0, 2, 3
    let enabled = [true, false, true, true];
    assert_eq!(move_enabled(&enabled, None, 1), Some(0));
    assert_eq!(move_enabled(&enabled, None, -1), Some(3));
    assert_eq!(move_enabled(&enabled, Some(0), 1), Some(2));
    assert_eq!(move_enabled(&enabled, Some(2), 1), Some(3));
    assert_eq!(move_enabled(&enabled, Some(3), 1), Some(0));
    assert_eq!(move_enabled(&enabled, Some(0), -1), Some(3));
    assert_eq!(move_enabled(&enabled, Some(3), -3), Some(3));
    assert_eq!(move_enabled(&enabled, Some(3), -4), Some(2));
}

#[test]
fn roving_handles_empty_or_disabled_inputs() {
    assert_eq!(move_enabled(&[], None, 1), None);
    assert_eq!(move_enabled(&[false, false], Some(0), 1), None);
    // Disabled current steps to next/prev enabled slot.
    let enabled = [false, true, false, true];
    assert_eq!(move_enabled(&enabled, Some(0), 1), Some(1));
    assert_eq!(move_enabled(&enabled, Some(3), -1), Some(1));
    assert_eq!(move_enabled(&enabled, Some(2), 1), Some(3));
    assert_eq!(move_enabled(&enabled, Some(2), -1), Some(1));
    assert_eq!(move_enabled(&enabled, Some(2), 0), Some(1));
}

#[test]
fn typeahead_accumulates_and_repeats_same_letter_cycles() {
    let slots = [
        (0, "Edit"),
        (1, "Sort"),
        (2, "Select"),
        (3, "Open"),
        (4, "Sun"),
    ];
    assert_eq!(typeahead_index(&slots, "op", Some(0)), Some(3));
    assert_eq!(typeahead_index(&slots, "s", None), Some(1));
    assert_eq!(typeahead_index(&slots, "s", Some(1)), Some(2));
    assert_eq!(typeahead_index(&slots, "ss", Some(2)), Some(4));
    assert_eq!(typeahead_index(&slots, "S", Some(4)), Some(1), "wraps");
    assert_eq!(typeahead_index(&slots, "zzz", None), None);
    assert_eq!(typeahead_index(&slots, "", None), None);

    assert_eq!(next_typeahead_buffer("", 's', 0), "s");
    assert_eq!(next_typeahead_buffer("s", 'u', 100), "su");
    assert_eq!(next_typeahead_buffer("su", 'n', 50), "sun");
    assert_eq!(
        next_typeahead_buffer("sun", 's', TYPEAHEAD_RESET_MS + 1),
        "s"
    );
}

#[test]
fn modal_focus_ring_wraps_and_handles_empty() {
    assert_eq!(next_ring_index(0, None, false), None);
    assert_eq!(next_ring_index(2, None, false), Some(0));
    assert_eq!(next_ring_index(2, None, true), Some(1));
    assert_eq!(next_ring_index(2, Some(0), false), Some(1));
    assert_eq!(next_ring_index(2, Some(1), false), Some(0));
    assert_eq!(next_ring_index(2, Some(0), true), Some(1));
}
