use crate::logic::ime::{ESCAPE_GUARD_MS, ImeSignal, ImeState};

#[test]
fn preedit_blocks_escape_even_after_long_composition() {
    let mut ime = ImeState::default();
    assert!(!ime.blocks_escape(1_000));
    ime.handle_signal(ImeSignal::PreeditStart, 1_000);
    assert!(ime.preedit_active());
    assert!(ime.blocks_escape(1_001));
    assert!(ime.blocks_escape(61_000));
}

#[test]
fn clear_and_commit_guard_immediate_escape_but_release_later() {
    for signal in [ImeSignal::PreeditClear, ImeSignal::Commit] {
        let mut ime = ImeState::default();
        ime.handle_signal(ImeSignal::PreeditStart, 1_000);
        ime.handle_signal(signal, 1_050);
        assert!(!ime.preedit_active());
        assert!(ime.blocks_escape(1_050));
        assert!(ime.blocks_escape(1_050 + ESCAPE_GUARD_MS - 1));
        assert!(!ime.blocks_escape(1_050 + ESCAPE_GUARD_MS));
        assert!(!ime.blocks_escape(1_050 + 5_000));
    }
}

#[test]
fn stray_empty_preedit_does_not_block_escape_and_closed_clears_active() {
    let mut ime = ImeState::default();
    ime.handle_signal(ImeSignal::PreeditClear, 2_000);
    assert!(!ime.blocks_escape(2_001));

    ime.handle_signal(ImeSignal::PreeditStart, 3_000);
    ime.handle_signal(ImeSignal::Closed, 3_010);
    assert!(!ime.preedit_active());
    assert!(ime.blocks_escape(3_020));
    assert!(!ime.blocks_escape(3_200));

    ime.handle_signal(ImeSignal::PreeditStart, 4_000);
    ime.handle_signal(ImeSignal::Opened, 4_050);
    assert!(!ime.preedit_active());
    assert!(!ime.blocks_escape(4_060));
}
