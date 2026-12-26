//! Pure progress curve state advanced by explicit frame timestamps.

use std::time::{Duration, Instant};

use super::{Curve, progress};

/// Widget-owned progress value driven only by explicit frame timestamps.
///
/// Both slide offset and palette fade read the same `value`, so a single widget
/// instance never has two clocks disagreeing. Retargeting mid-flight starts from
/// the current eased value (after catching up to the frame timestamp).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionValue {
    pub value: f32,
    pub from: f32,
    pub target: f32,
    pub duration: Duration,
    pub started: Option<Instant>,
    pub curve: Curve,
}

impl MotionValue {
    pub fn new(value: f32) -> Self {
        Self {
            value,
            from: value,
            target: value,
            duration: Duration::ZERO,
            started: None,
            curve: Curve::Linear,
        }
    }

    pub fn advance(
        &mut self,
        open: bool,
        open_duration: Duration,
        close_duration: Duration,
        now: Instant,
    ) {
        self.advance_with_curves(
            open,
            open_duration,
            close_duration,
            Curve::Menu,
            Curve::Overlay,
            now,
        );
    }

    pub fn advance_with_curves(
        &mut self,
        open: bool,
        open_duration: Duration,
        close_duration: Duration,
        open_curve: Curve,
        close_curve: Curve,
        now: Instant,
    ) {
        if let Some(started) = self.started {
            let t = progress(now.saturating_duration_since(started), self.duration);
            if t >= 1.0 {
                self.value = self.target;
                self.started = None;
            } else {
                let eased = self.curve.evaluate(t);
                self.value = self.from + (self.target - self.from) * eased;
            }
        }
        let target = if open { 1.0 } else { 0.0 };
        if (self.target - target).abs() > 1.0e-4 {
            self.from = self.value;
            self.target = target;
            self.duration = if open { open_duration } else { close_duration };
            self.curve = if open { open_curve } else { close_curve };
            if (self.from - target).abs() < 1.0e-3 {
                self.value = target;
                self.started = None;
            } else {
                self.started = Some(now);
            }
        }
    }

    pub fn is_animating(&self) -> bool {
        self.started.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_value_reverses_mid_close_from_current_value() {
        let start = Instant::now();
        let open_dur = Duration::from_millis(120);
        let close_dur = Duration::from_millis(80);
        let mut motion = MotionValue::new(0.0);
        motion.advance(true, open_dur, close_dur, start);
        assert_eq!(motion.value, 0.0);
        motion.advance(true, open_dur, close_dur, start + Duration::from_millis(32));
        let mid_open = motion.value;
        assert!(mid_open > 0.5);

        let close_at = start + Duration::from_millis(40);
        let mut reference = MotionValue::new(0.0);
        reference.advance(true, open_dur, close_dur, start);
        reference.advance(true, open_dur, close_dur, close_at);
        motion.advance(false, open_dur, close_dur, close_at);
        assert!((motion.value - reference.value).abs() < 1.0e-6);
        assert!(motion.value > mid_open);
        assert_eq!(motion.from, reference.value);
        assert_eq!(motion.target, 0.0);

        motion.advance(
            false,
            open_dur,
            close_dur,
            close_at + Duration::from_millis(80),
        );
        assert_eq!(motion.value, 0.0);
        assert!(!motion.is_animating());
    }
}
