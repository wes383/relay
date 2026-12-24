//! VSync-aligned frame tick driver for active motion transitions.
//!
//! The raw listener stays subscribed from startup so the very first animation
//! never misses its kick-off redraw, but it only forwards `RedrawRequested`
//! events while the atomic gate is enabled (only while app animations or a
//! toast's enter/exit motion are active). While a transition is active, each
//! forwarded tick triggers an update whose redraw request schedules the next
//! frame on the window's presentation cadence instead of a fixed timer.
//! Deadline-only work (save debounce, toast auto-expire) is polled separately
//! at a low fixed cadence so idle UI is not redrawn every vsync.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::{Event, Subscription, event, window};

use super::Message;

static FRAME_TICKS_ENABLED: AtomicBool = AtomicBool::new(false);

/// Enables or pauses frame ticks; called once after every app update.
pub(super) fn set_enabled(enabled: bool) {
    FRAME_TICKS_ENABLED.store(enabled, Ordering::Relaxed);
}

/// Always-on listener that only emits `FrameTick` while frame ticks are enabled.
pub(super) fn subscription() -> Subscription<Message> {
    event::listen_raw(frame_tick_event)
}

fn frame_tick_event(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
    if !FRAME_TICKS_ENABLED.load(Ordering::Relaxed) {
        return None;
    }

    match event {
        Event::Window(window::Event::RedrawRequested(_)) => Some(Message::FrameTick),
        _ => None,
    }
}
