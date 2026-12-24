use std::time::Duration;

use crate::logic::animation::{
    Curve, flip_initial_offset, flip_offset, progress, sheet_slide_offset,
};

#[test]
fn curves_hit_endpoints_and_stay_monotonic() {
    for curve in [Curve::Linear, Curve::Sheet, Curve::Sidebar] {
        assert_eq!(curve.evaluate(-1.0), 0.0);
        assert_eq!(curve.evaluate(0.0), 0.0);
        assert_eq!(curve.evaluate(1.0), 1.0);
        assert_eq!(curve.evaluate(2.0), 1.0);
        let mut previous = 0.0;
        for step in 1..=20 {
            let value = curve.evaluate(step as f32 / 20.0);
            assert!(value >= previous - 1.0e-4, "{curve:?} regressed at {step}");
            previous = value;
        }
    }
}

#[test]
fn sidebar_curve_matches_fast_out_finish() {
    let early = Curve::Sidebar.evaluate(0.25);
    let late = Curve::Sidebar.evaluate(0.75);
    assert!(early > 0.6, "expected fast start, got {early}");
    assert!(late > 0.95, "expected settled end, got {late}");
}

#[test]
fn flip_offset_keeps_prior_visual_position_then_decays() {
    assert_eq!(flip_initial_offset(0.0, 0, 1, 34.0), -34.0);
    assert_eq!(flip_initial_offset(-12.0, 2, 0, 38.0), 64.0);
    assert_eq!(flip_initial_offset(0.0, 3, 3, 34.0), 0.0);
    assert_eq!(flip_offset(-34.0, 0.0), -34.0);
    assert_eq!(flip_offset(-34.0, 1.0), 0.0);
    assert!(flip_offset(-34.0, 0.5) > -10.0);
}

#[test]
fn sheet_slide_enters_from_requested_edge_and_settles() {
    assert_eq!(sheet_slide_offset(0.0, true, 280.0), -280.0);
    assert_eq!(sheet_slide_offset(0.0, false, 360.0), 360.0);
    assert_eq!(sheet_slide_offset(1.0, true, 280.0), 0.0);
    assert_eq!(sheet_slide_offset(1.0, false, 360.0), 0.0);
    assert_eq!(sheet_slide_offset(1.5, false, 360.0), 0.0);
}

#[test]
fn progress_clamps_and_handles_zero_duration() {
    assert_eq!(
        progress(Duration::from_millis(95), Duration::from_millis(190)),
        0.5
    );
    assert_eq!(
        progress(Duration::from_millis(300), Duration::from_millis(190)),
        1.0
    );
    assert_eq!(progress(Duration::from_millis(5), Duration::ZERO), 1.0);
}
