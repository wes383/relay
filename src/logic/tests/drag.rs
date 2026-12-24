use crate::logic::drag::{
    DRAG_THRESHOLD_PX, DRAG_THRESHOLD_SQ, Point2, clamp_preview_origin, exceeds_drag_threshold,
};
use crate::logic::task_mutations::{ListDropPosition, reorder_id_order};

#[test]
fn drag_threshold_is_shared_five_pixels() {
    assert_eq!(DRAG_THRESHOLD_PX, 5.0);
    assert_eq!(DRAG_THRESHOLD_SQ, 25.0);
    let start = Point2::new(100.0, 50.0);
    assert!(!exceeds_drag_threshold(start, start));
    assert!(!exceeds_drag_threshold(start, Point2::new(104.99, 50.0)));
    assert!(!exceeds_drag_threshold(start, Point2::new(102.0, 53.0)));
    assert!(exceeds_drag_threshold(start, Point2::new(105.0, 50.0)));
    assert!(exceeds_drag_threshold(start, Point2::new(95.0, 50.0)));
    assert!(exceeds_drag_threshold(start, Point2::new(103.0, 54.0)));
}

#[test]
fn preview_origin_clamps_into_viewport_on_all_sides() {
    let viewport = Point2::new(1440.0, 900.0);
    let preview = Point2::new(300.0, 180.0);
    let interior = Point2::new(200.0, 120.0);
    assert_eq!(clamp_preview_origin(interior, preview, viewport), interior);
    assert_eq!(
        clamp_preview_origin(Point2::new(-40.0, -12.0), preview, viewport),
        Point2::new(0.0, 0.0)
    );
    assert_eq!(
        clamp_preview_origin(Point2::new(1400.0, 890.0), preview, viewport),
        Point2::new(1140.0, 720.0)
    );
    assert_eq!(
        clamp_preview_origin(
            Point2::new(50.0, 50.0),
            Point2::new(1600.0, 1000.0),
            viewport
        ),
        Point2::new(0.0, 0.0)
    );
    assert_eq!(
        clamp_preview_origin(Point2::new(f32::NAN, 10.0), preview, viewport),
        Point2::new(0.0, 10.0)
    );
}

#[test]
fn reorder_id_order_permutates_working_ids_without_touching_input() {
    let current = vec![
        "a".to_owned(),
        "b".to_owned(),
        "c".to_owned(),
        "d".to_owned(),
    ];
    let snapshot = current.clone();
    assert_eq!(
        reorder_id_order(&current, "d", "a", ListDropPosition::Before),
        Some(vec![
            "d".to_owned(),
            "a".to_owned(),
            "b".to_owned(),
            "c".to_owned()
        ])
    );
    assert_eq!(
        reorder_id_order(&current, "a", "c", ListDropPosition::After),
        Some(vec![
            "b".to_owned(),
            "c".to_owned(),
            "a".to_owned(),
            "d".to_owned()
        ])
    );
    assert_eq!(
        reorder_id_order(&current, "a", "b", ListDropPosition::Before),
        Some(current.clone())
    );
    assert_eq!(
        reorder_id_order(&current, "a", "a", ListDropPosition::Before),
        None
    );
    assert_eq!(
        reorder_id_order(&current, "missing", "b", ListDropPosition::After),
        None
    );
    assert_eq!(
        reorder_id_order(&current, "a", "missing", ListDropPosition::After),
        None
    );
    assert_eq!(current, snapshot);
}
