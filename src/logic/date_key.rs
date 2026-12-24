//! Date-key helpers shared by the logic layer.
//!
//! Date keys are canonical local dates (`YYYY-MM-DD`). Arithmetic uses
//! `chrono::NaiveDate`; timestamps are local milliseconds and never go through
//! UTC conversions.

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Weekday};

/// Strictly parse `YYYY-MM-DD` (zero-padded, real calendar date).
pub fn parse_date_key(date_key: &str) -> Option<NaiveDate> {
    let bytes = date_key.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return None;
    }

    let year: i32 = date_key[0..4].parse().ok()?;
    if !(1..=9999).contains(&year) {
        return None;
    }
    let month: u32 = date_key[5..7].parse().ok()?;
    let day: u32 = date_key[8..10].parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

pub fn format_date_key(date: NaiveDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

/// Add days to a date key. Panics on an invalid key (logic assumes valid keys).
pub fn add_days(date_key: &str, days: i64) -> String {
    let date = parse_date_key(date_key).expect("valid date key");
    format_date_key(
        date.checked_add_signed(Duration::days(days))
            .expect("date overflow"),
    )
}

/// Signed day difference `date_key - base_key`.
pub fn days_between(date_key: &str, base_key: &str) -> i64 {
    let a = parse_date_key(date_key).expect("valid date key");
    let b = parse_date_key(base_key).expect("valid date key");
    a.signed_duration_since(b).num_days()
}

/// JavaScript `Date#getDay()` numbering: Sunday = 0 … Saturday = 6.
pub fn weekday_sunday_zero(date: NaiveDate) -> u8 {
    date.weekday().num_days_from_sunday() as u8
}

pub fn weekday_of_date_key(date_key: &str) -> Option<u8> {
    parse_date_key(date_key).map(weekday_sunday_zero)
}

/// Local calendar date key for a Unix timestamp in milliseconds.
pub fn to_date_key_local(timestamp_ms: i64) -> String {
    format_date_key(local_datetime_from_millis(timestamp_ms).date())
}

pub fn local_datetime_from_millis(timestamp_ms: i64) -> NaiveDateTime {
    Local
        .timestamp_millis_opt(timestamp_ms)
        .single()
        .expect("timestamp in local range")
        .naive_local()
}

pub fn local_time_from_millis(timestamp_ms: i64) -> chrono::NaiveTime {
    local_datetime_from_millis(timestamp_ms).time()
}

/// Milliseconds for a local wall-clock moment (never treated as UTC).
pub fn local_timestamp_ms(date: NaiveDate, hour: u32, minute: u32) -> i64 {
    let naive = date.and_hms_opt(hour, minute, 0).expect("valid local time");
    let datetime = match Local.from_local_datetime(&naive) {
        chrono::LocalResult::Single(datetime) => datetime,
        chrono::LocalResult::Ambiguous(earlier, _) => earlier,
        chrono::LocalResult::None => panic!("local time does not exist"),
    };
    datetime.timestamp_millis()
}

/// Build a local timestamp from `YYYY-MM-DD` plus hour/minute.
pub fn local_timestamp_for_date_key(date_key: &str, hour: u32, minute: u32) -> i64 {
    local_timestamp_ms(
        parse_date_key(date_key).expect("valid date key"),
        hour,
        minute,
    )
}

pub fn weekday_from_index(index: u8) -> Weekday {
    match index {
        0 => Weekday::Sun,
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        _ => Weekday::Sat,
    }
}
