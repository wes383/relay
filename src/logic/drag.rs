//! Shared drag threshold and preview positioning math (pure, no Iced or IO).

/// Movement threshold shared by list, board, and calendar drag sessions.
pub const DRAG_THRESHOLD_PX: f32 = 5.0;
/// Squared pixel distance equivalent to [`DRAG_THRESHOLD_PX`].
pub const DRAG_THRESHOLD_SQ: f32 = DRAG_THRESHOLD_PX * DRAG_THRESHOLD_PX;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

impl Point2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Returns true once the pointer has travelled at least the 5 px drag threshold.
pub fn exceeds_drag_threshold(start: Point2, current: Point2) -> bool {
    let dx = current.x - start.x;
    let dy = current.y - start.y;
    dx * dx + dy * dy >= DRAG_THRESHOLD_SQ
}

/// Clamps a floating drag preview's top-left origin inside the viewport so it
/// never spills off the right or bottom edge and never crosses the top or left.
pub fn clamp_preview_origin(
    desired: Point2,
    preview_size: Point2,
    viewport_size: Point2,
) -> Point2 {
    let max_x = (viewport_size.x - preview_size.x).max(0.0);
    let max_y = (viewport_size.y - preview_size.y).max(0.0);
    Point2::new(
        if desired.x.is_finite() {
            desired.x.clamp(0.0, max_x)
        } else {
            0.0
        },
        if desired.y.is_finite() {
            desired.y.clamp(0.0, max_y)
        } else {
            0.0
        },
    )
}
