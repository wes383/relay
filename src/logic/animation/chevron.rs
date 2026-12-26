//! Rotation angles for chevron icons (Lucide `chevron-down` geometry).

use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

/// Rotation duration matching Web `transition-transform duration-200 ease-out`.
pub const CHEVRON_DURATION: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChevronRotation {
    /// Disclosure chevron: 0 deg when open, -90 deg when closed (points right).
    Disclosure,
    /// Dropdown/select trigger chevron: 0 deg when closed, 180 deg when open (points up).
    Dropdown,
}

impl ChevronRotation {
    /// Returns clockwise screen-space radians for an eased `open_progress` in 0..1.
    pub fn angle(self, open_progress: f32) -> f32 {
        let p = open_progress.clamp(0.0, 1.0);
        match self {
            Self::Disclosure => (1.0 - p) * (-FRAC_PI_2),
            Self::Dropdown => p * PI,
        }
    }
}

/// Rotates a 2D vector by screen-space clockwise radians (y down).
#[cfg(test)]
fn rotate_xy(x: f32, y: f32, angle: f32) -> (f32, f32) {
    (
        x * angle.cos() - y * angle.sin(),
        x * angle.sin() + y * angle.cos(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disclosure_minus_90_points_right_like_web_minus_rotate_90() {
        let closed_angle = ChevronRotation::Disclosure.angle(0.0);
        let (x, y) = rotate_xy(0.0, 1.0, closed_angle);
        assert!((x - 1.0).abs() < 1.0e-6 && y.abs() < 1.0e-6);
        assert_eq!(ChevronRotation::Disclosure.angle(1.0), 0.0);
    }

    #[test]
    fn dropdown_half_turn_points_up() {
        let open_angle = ChevronRotation::Dropdown.angle(1.0);
        let (x, y) = rotate_xy(0.0, 1.0, open_angle);
        assert!(x.abs() < 1.0e-5 && (y + 1.0).abs() < 1.0e-5);
        assert_eq!(ChevronRotation::Dropdown.angle(0.0), 0.0);
    }
}
