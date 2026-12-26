//! Shared motion curves and timing constants for desktop UI transitions.

use std::time::Duration;

mod chevron;
mod motion;
pub use self::chevron::{CHEVRON_DURATION, disclosure_angle};
pub use self::motion::MotionValue;

/// Toggle switch thumb slide duration.
pub const SWITCH_DURATION: Duration = Duration::from_millis(150);
/// Shortened from Web's 190 ms FLIP so desktop motion stays responsive.
pub const LIST_FLIP_DURATION: Duration = Duration::from_millis(110);
/// During sidebar lists expand; collapse uses the shorter close duration.
pub const SIDEBAR_SECTION_DURATION: Duration = Duration::from_millis(80);
/// Sidebar lists collapse/收起 duration.
pub const SIDEBAR_SECTION_CLOSE_DURATION: Duration = Duration::from_millis(55);
/// List view task group body expand duration (Web uses 300 ms grid-rows; shortened
/// slightly for desktop density with the same `Curve::Sidebar` cubic-bezier).
pub const GROUP_REVEAL_DURATION: Duration = Duration::from_millis(220);
/// List view task group body collapse duration.
pub const GROUP_REVEAL_CLOSE_DURATION: Duration = Duration::from_millis(180);
/// Sheet content slide duration; shortened from Web's 200 ms for desktop.
pub const SHEET_DURATION: Duration = Duration::from_millis(130);
/// Sheet content close duration.
pub const SHEET_CLOSE_DURATION: Duration = Duration::from_millis(85);
/// Sheet backdrop fade duration; shortened from Web's 100 ms for desktop.
pub const BACKDROP_DURATION: Duration = Duration::from_millis(60);
/// Sheet backdrop close fade duration.
pub const BACKDROP_CLOSE_DURATION: Duration = Duration::from_millis(35);
/// Dialogs, alert dialogs, and the command palette enter duration; shortened
/// from Web's 100 ms for desktop.
pub const OVERLAY_DURATION: Duration = Duration::from_millis(60);
/// Dialog/command palette close duration (shorter than enter).
pub const OVERLAY_CLOSE_DURATION: Duration = Duration::from_millis(35);
/// Dropdowns, selects, context menus, popovers, and date pickers enter
/// duration. Paired with `Curve::Menu` so the first frame already shows motion.
pub const MENU_DURATION: Duration = Duration::from_millis(120);
/// Menu close duration (shorter than enter).
pub const MENU_CLOSE_DURATION: Duration = Duration::from_millis(80);
/// Context-menu submenu enter duration.
pub const SUBMENU_DURATION: Duration = Duration::from_millis(100);
/// Context-menu submenu close duration.
pub const SUBMENU_CLOSE_DURATION: Duration = Duration::from_millis(70);
/// Sidebar collapse/expand and docked inspector open width duration; shortened
/// from Web's 300 ms panel width transition for desktop.
pub const PANEL_DURATION: Duration = Duration::from_millis(120);
/// Sidebar and inspector close width duration (shorter than open).
pub const PANEL_CLOSE_DURATION: Duration = Duration::from_millis(80);
/// Toast enter transition duration; shortened from 180 ms for desktop.
pub const TOAST_MOTION_DURATION: Duration = Duration::from_millis(90);
/// Toast exit transition duration (shorter than enter).
pub const TOAST_EXIT_DURATION: Duration = Duration::from_millis(50);
/// Web menu side offset (`slide-in-from-*-2`, 0.5rem). Also used as the small
/// vertical travel for dialogs and the command palette.
pub const OVERLAY_SLIDE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Linear,
    Sheet,
    Sidebar,
    Overlay,
    Menu,
    /// Tailwind `ease-out` (`transition-transform` default).
    Chevron,
}

impl Curve {
    pub fn evaluate(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Sheet => cubic_bezier(0.4, 0.0, 0.2, 1.0, t),
            Self::Sidebar => cubic_bezier(0.22, 1.0, 0.36, 1.0, t),
            Self::Menu => cubic_bezier(0.2, 0.9, 0.25, 1.0, t),
            Self::Chevron => cubic_bezier(0.0, 0.0, 0.2, 1.0, t),
            // Tailwind default `ease` used by `tw-animate-css`.
            Self::Overlay => cubic_bezier(0.25, 0.1, 0.25, 1.0, t),
        }
    }
}

/// Evaluates a CSS-style cubic-bezier easing curve at progress `t`.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let mut low = 0.0f32;
    let mut high = 1.0f32;
    let mut u = t;
    for _ in 0..24 {
        let x = bezier(u, x1, x2);
        if (x - t).abs() < 1.0e-5 {
            break;
        }
        if x < t {
            low = u;
        } else {
            high = u;
        }
        u = (low + high) * 0.5;
    }
    bezier(u, y1, y2).clamp(0.0, 1.0)
}

fn bezier(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

/// FLIP start offset that keeps a moved row visually where it was before reorder.
pub fn flip_initial_offset(
    current_offset: f32,
    old_index: usize,
    new_index: usize,
    row_pitch: f32,
) -> f32 {
    current_offset + (old_index as f32 - new_index as f32) * row_pitch
}

/// Horizontal slide offset for a side sheet entering at `progress` 0..1.
///
/// Iced has no group-opacity primitive, so sheets slide their full panel width
/// off-screen instead of relying on Web's short offset plus fade.
pub fn sheet_slide_offset(progress: f32, from_left: bool, distance: f32) -> f32 {
    let remaining = 1.0 - progress.clamp(0.0, 1.0);
    if from_left {
        -distance * remaining
    } else {
        distance * remaining
    }
}

/// Vertical slide offset remaining at `progress` 0..1.
///
/// Menus that open below their trigger start 8 px above the final position
/// (Web `slide-in-from-top-2`); menus that flip above start below instead.
/// Scale transforms are intentionally avoided because Iced's wgpu renderer
/// multiplies text and SVG rasterization sizes by the transform scale, which
/// would re-shape and re-upload glyphs on every animation frame.
pub fn overlay_slide_offset(progress: f32, above: bool, distance: f32) -> f32 {
    let remaining = 1.0 - progress.clamp(0.0, 1.0);
    if above {
        distance * remaining
    } else {
        -distance * remaining
    }
}

/// Decaying offset from a FLIP start value to zero at `progress` 0..1.
pub fn flip_offset(from: f32, progress: f32) -> f32 {
    from * (1.0 - Curve::Sidebar.evaluate(progress))
}

/// Normalized elapsed progress for a duration, guarding zero durations.
pub fn progress(elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() {
        return 1.0;
    }
    (elapsed.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_slide_direction_follows_placement() {
        assert_eq!(
            overlay_slide_offset(0.0, false, OVERLAY_SLIDE),
            -OVERLAY_SLIDE
        );
        assert_eq!(
            overlay_slide_offset(0.0, true, OVERLAY_SLIDE),
            OVERLAY_SLIDE
        );
        assert_eq!(overlay_slide_offset(1.0, false, OVERLAY_SLIDE), 0.0);
        assert_eq!(overlay_slide_offset(1.0, true, OVERLAY_SLIDE), 0.0);
    }

    #[test]
    fn overlay_curve_has_tailwind_ease_endpoints() {
        assert_eq!(Curve::Overlay.evaluate(0.0), 0.0);
        assert_eq!(Curve::Overlay.evaluate(1.0), 1.0);
        let mid = Curve::Overlay.evaluate(0.5);
        assert!(mid > 0.0 && mid < 1.0);
    }

    #[test]
    fn menu_curve_shows_motion_on_first_frame() {
        let t = Curve::Menu.evaluate(16.0 / 120.0);
        assert!(
            t > 0.35 && t < 0.75,
            "expected visible first-frame motion, got {t}"
        );
        assert_eq!(Curve::Menu.evaluate(0.0), 0.0);
        assert_eq!(Curve::Menu.evaluate(1.0), 1.0);
    }
}
