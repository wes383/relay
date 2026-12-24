//! Injectable clock so domain timestamps, deadlines, and persistence timers are deterministic in tests.

use std::time::Instant;

use super::workspace_data::now_millis;

/// Copyable clock backed by function pointers (no allocation, no trait objects).
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    wall_millis: fn() -> i64,
    monotonic: fn() -> Instant,
}

impl Clock {
    pub const fn new(wall_millis: fn() -> i64, monotonic: fn() -> Instant) -> Self {
        Self {
            wall_millis,
            monotonic,
        }
    }

    pub fn system() -> Self {
        Self::new(now_millis, Instant::now)
    }

    pub fn now_millis(self) -> i64 {
        (self.wall_millis)()
    }

    pub fn now_instant(self) -> Instant {
        (self.monotonic)()
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::system()
    }
}
