//! Pure persistence scheduling: debounce, single-writer sequencing, retries, and close flush.

use std::time::{Duration, Instant};

pub const SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
pub const SAVE_RETRY_BASE: Duration = Duration::from_secs(2);
pub const SAVE_RETRY_MAX: Duration = Duration::from_secs(30);

pub fn save_retry_delay(attempt: u32) -> Duration {
    let factor = 1_u32
        .checked_shl(attempt.saturating_sub(1).min(8))
        .unwrap_or(256);
    (SAVE_RETRY_BASE.saturating_mul(factor)).min(SAVE_RETRY_MAX)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SaveDebounce {
    dirty_since: Option<Instant>,
}

impl SaveDebounce {
    pub fn mark_dirty(&mut self, now: Instant) {
        self.dirty_since = Some(now);
    }

    pub fn clear(&mut self) {
        self.dirty_since = None;
    }

    pub fn is_pending(&self) -> bool {
        self.dirty_since.is_some()
    }

    pub fn due(&mut self, now: Instant) -> bool {
        let Some(since) = self.dirty_since else {
            return false;
        };
        if now.saturating_duration_since(since) < SAVE_DEBOUNCE {
            return false;
        }
        self.dirty_since = None;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClosePhase {
    #[default]
    Idle,
    Waiting,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveTick {
    None,
    Start(u64),
    ExitNow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveCompleted {
    Ignored,
    Idle,
    Next(u64),
    RetryScheduled,
    CloseFailed,
    ExitNow,
}

/// Enforces at most one write task in flight so snapshots never overwrite each other.
/// Dirty flags are only cleared once a write is dispatched and re-established on failure.
#[derive(Debug, Default)]
pub struct SaveCoordinator {
    debounce: SaveDebounce,
    in_flight: Option<u64>,
    next_seq: u64,
    dirty_during_flight: bool,
    retry_at: Option<Instant>,
    retry_attempt: u32,
    close_phase: ClosePhase,
    last_error: Option<String>,
}

impl SaveCoordinator {
    pub fn mark_dirty(&mut self, now: Instant) {
        self.debounce.mark_dirty(now);
        if self.in_flight.is_some() {
            self.dirty_during_flight = true;
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.debounce.is_pending() || self.dirty_during_flight
    }

    pub fn in_flight(&self) -> Option<u64> {
        self.in_flight
    }

    pub fn close_phase(&self) -> ClosePhase {
        self.close_phase
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn retry_attempt(&self) -> u32 {
        self.retry_attempt
    }

    pub fn needs_polling(&self) -> bool {
        if self.close_phase == ClosePhase::Failed {
            return false;
        }
        self.debounce.is_pending()
            || self.retry_at.is_some()
            || self.close_phase == ClosePhase::Waiting
    }

    pub fn poll(&mut self, now: Instant) -> SaveTick {
        if self.in_flight.is_some() || self.close_phase == ClosePhase::Failed {
            return SaveTick::None;
        }
        if self.close_phase == ClosePhase::Waiting {
            return SaveTick::Start(self.start_next(now));
        }
        if let Some(at) = self.retry_at {
            if now < at {
                return SaveTick::None;
            }
            self.retry_at = None;
            if self.is_dirty() {
                return SaveTick::Start(self.start_next(now));
            }
        }
        if self.debounce.due(now) {
            SaveTick::Start(self.start_next(now))
        } else {
            SaveTick::None
        }
    }

    pub fn retry_now(&mut self, now: Instant) -> SaveTick {
        if self.in_flight.is_some() {
            return SaveTick::None;
        }
        self.retry_at = None;
        if self.close_phase == ClosePhase::Idle && (self.is_dirty() || self.last_error.is_some()) {
            SaveTick::Start(self.start_next(now))
        } else {
            SaveTick::None
        }
    }

    pub fn request_close(&mut self, now: Instant) -> SaveTick {
        if !self.is_dirty() && self.in_flight.is_none() {
            self.close_phase = ClosePhase::Idle;
            return SaveTick::ExitNow;
        }
        self.close_phase = ClosePhase::Waiting;
        self.retry_at = None;
        if self.in_flight.is_some() {
            SaveTick::None
        } else {
            SaveTick::Start(self.start_next(now))
        }
    }

    pub fn cancel_close(&mut self) {
        self.close_phase = ClosePhase::Idle;
    }

    pub fn complete(
        &mut self,
        seq: u64,
        result: Result<(), String>,
        now: Instant,
    ) -> SaveCompleted {
        if self.in_flight != Some(seq) {
            return SaveCompleted::Ignored;
        }
        self.in_flight = None;
        match result {
            Ok(()) => {
                self.last_error = None;
                self.retry_attempt = 0;
                self.retry_at = None;
                if self.dirty_during_flight && !self.debounce.is_pending() {
                    self.debounce.mark_dirty(now);
                }
                self.dirty_during_flight = false;
                if self.close_phase == ClosePhase::Waiting {
                    if self.debounce.is_pending() {
                        return SaveCompleted::Next(self.start_next(now));
                    }
                    self.close_phase = ClosePhase::Idle;
                    return SaveCompleted::ExitNow;
                }
                if self.debounce.due(now) {
                    return SaveCompleted::Next(self.start_next(now));
                }
                SaveCompleted::Idle
            }
            Err(error) => {
                self.last_error = Some(error);
                self.dirty_during_flight = false;
                self.debounce.mark_dirty(now);
                self.retry_attempt = self.retry_attempt.saturating_add(1);
                if self.close_phase == ClosePhase::Waiting {
                    self.close_phase = ClosePhase::Failed;
                    self.retry_at = None;
                    SaveCompleted::CloseFailed
                } else {
                    self.retry_at = Some(now + save_retry_delay(self.retry_attempt));
                    SaveCompleted::RetryScheduled
                }
            }
        }
    }

    fn start_next(&mut self, _now: Instant) -> u64 {
        self.debounce.clear();
        self.dirty_during_flight = false;
        self.retry_at = None;
        self.next_seq = self.next_seq.saturating_add(1);
        let seq = self.next_seq;
        self.in_flight = Some(seq);
        seq
    }
}
