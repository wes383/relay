use std::time::{Duration, Instant};

use crate::logic::persistence::{
    ClosePhase, SAVE_DEBOUNCE, SaveCompleted, SaveCoordinator, SaveDebounce, SaveTick,
    save_retry_delay,
};

#[test]
fn debounce_waits_for_quiet_period_and_resets_on_new_change() {
    let start = Instant::now();
    let mut debounce = SaveDebounce::default();
    assert!(!debounce.is_pending());
    assert!(!debounce.due(start));

    debounce.mark_dirty(start);
    assert!(debounce.is_pending());
    assert!(!debounce.due(start + SAVE_DEBOUNCE - Duration::from_millis(1)));

    debounce.mark_dirty(start + Duration::from_millis(300));
    assert!(!debounce.due(start + SAVE_DEBOUNCE));
    assert!(debounce.due(start + Duration::from_millis(800)));
    assert!(!debounce.is_pending());
    assert!(!debounce.due(start + Duration::from_millis(801)));
}

#[test]
fn single_writer_never_overlaps_and_picks_up_edits_made_during_write() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    q.mark_dirty(t0);
    assert_eq!(q.poll(t0 + Duration::from_millis(499)), SaveTick::None);
    let first = match q.poll(t0 + SAVE_DEBOUNCE) {
        SaveTick::Start(seq) => seq,
        other => panic!("expected save start, got {other:?}"),
    };

    q.mark_dirty(t0 + Duration::from_millis(600));
    assert_eq!(q.poll(t0 + Duration::from_secs(10)), SaveTick::None);

    // Debounce already elapsed during a long write -> chain follow-up at once.
    let done = q.complete(first, Ok(()), t0 + Duration::from_secs(10));
    let SaveCompleted::Next(second) = done else {
        panic!("expected immediate follow-up, got {done:?}");
    };
    assert_ne!(second, first);
    assert_eq!(q.in_flight(), Some(second));
    assert_eq!(
        q.complete(second, Ok(()), t0 + Duration::from_secs(11)),
        SaveCompleted::Idle
    );
    assert!(!q.is_dirty());
    assert!(!q.needs_polling());

    // Fresh edit during a write whose debounce is still active -> stay Idle until due.
    q.mark_dirty(t0 + Duration::from_secs(11));
    let SaveTick::Start(third) = q.poll(t0 + Duration::from_secs(12)) else {
        panic!("expected third save to start");
    };
    q.mark_dirty(t0 + Duration::from_millis(12_100));
    assert_eq!(
        q.complete(third, Ok(()), t0 + Duration::from_millis(12_200)),
        SaveCompleted::Idle
    );
    assert!(q.is_dirty());
    assert_eq!(q.poll(t0 + Duration::from_millis(12_500)), SaveTick::None);
    let fourth = match q.poll(t0 + Duration::from_millis(12_600)) {
        SaveTick::Start(seq) => seq,
        other => panic!("expected debounced follow-up save, got {other:?}"),
    };
    assert_eq!(
        q.complete(fourth, Ok(()), t0 + Duration::from_secs(13)),
        SaveCompleted::Idle
    );
    assert!(!q.is_dirty());
    assert!(!q.needs_polling());
}

#[test]
fn stale_completion_cannot_clear_current_in_flight_write() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    q.mark_dirty(t0);
    let SaveTick::Start(seq) = q.poll(t0 + SAVE_DEBOUNCE) else {
        panic!("expected save start");
    };
    assert_eq!(q.complete(seq + 99, Ok(()), t0), SaveCompleted::Ignored);
    assert_eq!(q.in_flight(), Some(seq));
}

#[test]
fn write_failure_requeues_dirty_backs_off_and_recovers() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    q.mark_dirty(t0);
    let SaveTick::Start(first) = q.poll(t0 + SAVE_DEBOUNCE) else {
        panic!("expected first save");
    };
    let failed_at = t0 + Duration::from_secs(1);
    assert_eq!(
        q.complete(first, Err("locked by sync tool".into()), failed_at),
        SaveCompleted::RetryScheduled
    );
    assert!(q.is_dirty());
    assert_eq!(q.last_error(), Some("locked by sync tool"));
    assert_eq!(q.retry_attempt(), 1);
    assert_eq!(
        q.poll(failed_at + SAVE_DEBOUNCE + Duration::from_millis(1)),
        SaveTick::None
    );

    let retry_at = failed_at + save_retry_delay(1);
    assert_eq!(q.poll(retry_at - Duration::from_millis(1)), SaveTick::None);
    let SaveTick::Start(second) = q.poll(retry_at) else {
        panic!("expected retry after backoff");
    };
    assert_eq!(q.complete(second, Ok(()), retry_at), SaveCompleted::Idle);
    assert!(q.last_error().is_none());
    assert_eq!(q.retry_attempt(), 0);
    assert!(!q.is_dirty());
}

#[test]
fn close_waits_for_in_flight_then_flushes_latest_snapshot_and_exits() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    assert_eq!(q.request_close(t0), SaveTick::ExitNow);

    q.mark_dirty(t0);
    let SaveTick::Start(first) = q.poll(t0 + SAVE_DEBOUNCE) else {
        panic!("expected first save");
    };
    q.mark_dirty(t0 + Duration::from_millis(600));
    assert_eq!(
        q.request_close(t0 + Duration::from_millis(700)),
        SaveTick::None
    );
    assert_eq!(q.close_phase(), ClosePhase::Waiting);
    let SaveCompleted::Next(second) = q.complete(first, Ok(()), t0 + Duration::from_secs(1)) else {
        panic!("expected immediate follow-up save before exiting");
    };
    assert_eq!(
        q.complete(second, Ok(()), t0 + Duration::from_secs(1)),
        SaveCompleted::ExitNow
    );
}

#[test]
fn close_failure_blocks_exit_and_supports_retry_or_cancel() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    q.mark_dirty(t0);
    assert_eq!(q.close_phase(), ClosePhase::Idle);

    let first = match q.request_close(t0 + Duration::from_millis(10)) {
        SaveTick::Start(seq) => seq,
        other => panic!("expected close flush, got {other:?}"),
    };
    let failed_at = t0 + Duration::from_millis(50);
    assert_eq!(
        q.complete(first, Err("disk full".into()), failed_at),
        SaveCompleted::CloseFailed
    );
    assert_eq!(q.close_phase(), ClosePhase::Failed);
    assert!(!q.needs_polling());
    assert_eq!(q.poll(failed_at + Duration::from_secs(60)), SaveTick::None);

    let second = match q.request_close(failed_at + Duration::from_secs(1)) {
        SaveTick::Start(seq) => seq,
        other => panic!("expected retry close, got {other:?}"),
    };
    assert_eq!(
        q.complete(
            second,
            Err("still full".into()),
            failed_at + Duration::from_secs(1)
        ),
        SaveCompleted::CloseFailed
    );
    q.cancel_close();
    assert_eq!(q.close_phase(), ClosePhase::Idle);
    assert!(q.is_dirty());
    assert!(q.needs_polling());
}

#[test]
fn retry_now_skips_debounce_and_backoff() {
    let t0 = Instant::now();
    let mut q = SaveCoordinator::default();
    q.mark_dirty(t0);
    assert_eq!(q.retry_now(t0), SaveTick::Start(1));
}
