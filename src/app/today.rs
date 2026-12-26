//! Local-day tracking: midnight rollover timer and window focus refresh.

use std::time::Duration;

use chrono::{Local, TimeZone, Timelike};
use iced::window;
use iced::{Event, Task, event};

use super::{Message, RelayApp};
use crate::logic::calendar::now_minutes_local;
use crate::logic::workspace_data::{milliseconds_until_next_midnight, today_key};

pub(super) fn window_event(
    event: Event,
    _status: event::Status,
    window: window::Id,
) -> Option<Message> {
    match event {
        Event::Window(window::Event::Focused) => Some(Message::RefreshToday),
        Event::Window(window::Event::CloseRequested) => Some(Message::WindowCloseRequested(window)),
        _ => None,
    }
}

impl RelayApp {
    pub(crate) fn now_millis(&self) -> i64 {
        self.boot_config.clock.now_millis()
    }

    pub(crate) fn minutes_now(&self) -> i32 {
        Local
            .timestamp_millis_opt(self.boot_config.clock.now_millis())
            .single()
            .map(|dt| dt.hour() as i32 * 60 + dt.minute() as i32)
            .unwrap_or_else(now_minutes_local)
    }

    pub(super) fn refresh_today(&mut self) -> Task<Message> {
        if self.boot_config.fixed_today.is_none() {
            self.today = today_key();
        }
        self.refresh_quick_add_parse();
        self.midnight_delay = Duration::from_millis(milliseconds_until_next_midnight(
            self.boot_config.clock.now_millis(),
        ));
        Task::none()
    }
}
