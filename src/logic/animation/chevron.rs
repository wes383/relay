//! Rotation angles for chevron icons (Lucide `chevron-down` geometry).

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

/// Rotation duration matching Web `transition-transform duration-200 ease-out`.
pub const CHEVRON_DURATION: Duration = Duration::from_millis(200);

/// Disclosure chevron angle in clockwise screen-space radians: 0 deg when open,
/// -90 deg when closed (points right, matching Web `-rotate-90`).
pub fn disclosure_angle(open_progress: f32) -> f32 {
    (1.0 - open_progress.clamp(0.0, 1.0)) * (-FRAC_PI_2)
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
        let closed_angle = disclosure_angle(0.0);
        let (x, y) = rotate_xy(0.0, 1.0, closed_angle);
        assert!((x - 1.0).abs() < 1.0e-6 && y.abs() < 1.0e-6);
        assert_eq!(disclosure_angle(1.0), 0.0);
    }
}
