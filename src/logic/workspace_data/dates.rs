//! Date helpers and unique id generation for workspace data.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, NaiveDate, TimeZone};

use crate::logic::date_key::{self, format_date_key};

pub use crate::logic::date_key::{add_days, days_between};

pub fn to_date_key(date: NaiveDate) -> String {
    format_date_key(date)
}

pub fn today_key() -> String {
    date_key::to_date_key_local(now_millis())
}

/// Milliseconds until the next local midnight (with a 50 ms buffer), at least 1000 ms.
pub fn milliseconds_until_next_midnight(now_ms: i64) -> u64 {
    const MIDNIGHT_BUFFER_MS: i64 = 50;
    const DAY_MS: i64 = 86_400_000;

    let local_now = date_key::local_datetime_from_millis(now_ms);
    let next_date = local_now
        .date()
        .succ_opt()
        .expect("next calendar date exists");
    let midnight = next_date
        .and_hms_milli_opt(0, 0, 0, MIDNIGHT_BUFFER_MS as u32)
        .expect("valid midnight timestamp");
    let next_ms = match Local.from_local_datetime(&midnight) {
        chrono::LocalResult::Single(datetime) => datetime.timestamp_millis(),
        chrono::LocalResult::Ambiguous(earliest, _) => earliest.timestamp_millis(),
        chrono::LocalResult::None => next_date
            .and_hms_opt(1, 0, 0)
            .and_then(|fallback| Local.from_local_datetime(&fallback).earliest())
            .map(|datetime| datetime.timestamp_millis())
            .unwrap_or(now_ms.saturating_add(DAY_MS)),
    };
    next_ms.saturating_sub(now_ms).max(1000) as u64
}

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

fn base36(mut value: u128) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return "0".to_string();
    }
    let mut buffer = Vec::new();
    while value > 0 {
        buffer.push(DIGITS[(value % 36) as usize]);
        value /= 36;
    }
    buffer.reverse();
    String::from_utf8(buffer).expect("base36 digits are ASCII")
}

pub fn new_id(prefix: &str) -> String {
    let timestamp = now_millis().max(0) as u128;
    let counter = ID_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let entropy = (timestamp << 16) ^ counter ^ 0x5f3a_9c17;
    let token = base36(entropy);
    let tail_start = token.len().saturating_sub(5);
    format!("{prefix}-{}-{}", base36(timestamp), &token[tail_start..])
}
