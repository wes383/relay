//! Time format preference and 12/24-hour formatting (from `time-format.ts`).

use chrono::Timelike;
use serde::{Deserialize, Serialize};

use crate::logic::i18n::{Locale, primary_language, split_language_region};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeFormatPreference {
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "12h")]
    H12,
}

impl TimeFormatPreference {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::H12 => "12h",
        }
    }
}

pub const DEFAULT_TIME_FORMAT: TimeFormatPreference = TimeFormatPreference::H24;

pub const TIME_FORMAT_PREFERENCES: [TimeFormatPreference; 2] =
    [TimeFormatPreference::H24, TimeFormatPreference::H12];

pub fn normalize_time_format(value: Option<&str>) -> Option<TimeFormatPreference> {
    match value {
        Some("24h") => Some(TimeFormatPreference::H24),
        Some("12h") => Some(TimeFormatPreference::H12),
        _ => None,
    }
}

/// Hand-written subset of `Intl.DateTimeFormat#resolvedOptions().hour12`.
pub fn detect_time_format_from_languages<S: AsRef<str>>(languages: &[S]) -> TimeFormatPreference {
    let Some(primary) = primary_language(languages) else {
        return DEFAULT_TIME_FORMAT;
    };
    let (language, regions) = split_language_region(&primary);
    let has = |region: &str| regions.contains(&region);

    match language {
        "zh" => {
            if has("tw") || has("hk") || has("mo") || has("sg") {
                TimeFormatPreference::H12
            } else {
                TimeFormatPreference::H24
            }
        }
        "en" => {
            if has("gb") || has("ie") || has("za") {
                TimeFormatPreference::H24
            } else {
                TimeFormatPreference::H12
            }
        }
        "ko" | "ar" => TimeFormatPreference::H12,
        "es" if has("mx") => TimeFormatPreference::H12,
        _ => DEFAULT_TIME_FORMAT,
    }
}

fn parse_time_value(time: &str) -> Option<(u32, &str)> {
    let (hour_part, minute_part) = time.split_once(':')?;
    if hour_part.is_empty()
        || hour_part.len() > 2
        || !hour_part.bytes().all(|byte| byte.is_ascii_digit())
        || minute_part.len() != 2
        || !minute_part.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour: u32 = hour_part.parse().ok()?;
    if hour > 23 {
        return None;
    }
    Some((hour, minute_part))
}

pub fn format_time_value(
    time: Option<&str>,
    locale: Locale,
    time_format: TimeFormatPreference,
) -> String {
    let Some(time) = time else {
        return String::new();
    };
    if time.is_empty() {
        return String::new();
    }
    if time_format == TimeFormatPreference::H24 {
        return time.to_string();
    }
    let Some((hour, minute)) = parse_time_value(time) else {
        return time.to_string();
    };
    let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    let is_am = hour < 12;

    let period = crate::strings::messages(locale).date_picker;
    let am_pm = if is_am {
        period.period_am
    } else {
        period.period_pm
    };
    match locale {
        Locale::Zh => format!("{am_pm}{hour12}:{minute}"),
        Locale::En => format!("{hour12}:{minute} {am_pm}"),
    }
}

/// Parses `HH:MM` / `H:MM` into 24-hour `(hour, minute)` parts.
pub fn parse_clock_time(value: &str) -> Option<(u32, u32)> {
    let normalized = normalize_time_input(value)?;
    let (hour, minute) = normalized.split_once(':')?;
    Some((hour.parse().ok()?, minute.parse().ok()?))
}

/// Converts a 24-hour value to its 12-hour display value (12, 1..11).
pub fn display_hour_12(hour24: u32) -> u32 {
    match hour24 % 12 {
        0 => 12,
        hour => hour,
    }
}

/// Sets the hour part of a picker value, defaulting missing parts to `:00`.
pub fn time_with_hour(value: &str, hour24: u32) -> String {
    let (_, minute) = parse_clock_time(value).unwrap_or((0, 0));
    format!("{:02}:{:02}", hour24 % 24, minute)
}

/// Sets the minute part of a picker value, defaulting a missing hour to `00`.
pub fn time_with_minute(value: &str, minute: u32) -> String {
    let (hour, _) = parse_clock_time(value).unwrap_or((0, 0));
    format!("{hour:02}:{:02}", minute % 60)
}

/// Builds a 24-hour value from a 12-hour display hour and AM/PM choice.
pub fn time_from_hour_12(value: &str, hour12: u32, pm: bool) -> String {
    let hour24 = hour12 % 12 + if pm { 12 } else { 0 };
    time_with_hour(value, hour24)
}

/// Switches the picker value to AM or PM, preserving minute and committing `12:00`/`00:00` when empty.
pub fn time_with_period(value: &str, pm: bool) -> String {
    let Some((hour, minute)) = parse_clock_time(value) else {
        return if pm {
            "12:00".to_string()
        } else {
            "00:00".to_string()
        };
    };
    let hour = match (pm, hour >= 12) {
        (true, false) => hour + 12,
        (false, true) => hour - 12,
        _ => hour,
    };
    format!("{hour:02}:{minute:02}")
}

/// Selected column indices for the time picker: (hour, minute, period).
pub fn time_picker_selected_indices(
    value: &str,
    format: TimeFormatPreference,
) -> (Option<usize>, Option<usize>, Option<usize>) {
    let Some((hour, minute)) = parse_clock_time(value) else {
        return (None, None, None);
    };
    let hour_index = match format {
        TimeFormatPreference::H24 => hour as usize,
        TimeFormatPreference::H12 => match display_hour_12(hour) {
            12 => 0,
            other => other as usize,
        },
    };
    let period = (format == TimeFormatPreference::H12).then_some(usize::from(hour >= 12));
    (Some(hour_index), Some(minute as usize), period)
}

/// Accepts `H:MM` or `HH:MM` in 24-hour form and normalizes to `HH:MM`.
pub fn normalize_time_input(value: &str) -> Option<String> {
    let trimmed = value.trim();
    let (hour_part, minute_part) = trimmed.split_once(':')?;
    if hour_part.is_empty()
        || hour_part.len() > 2
        || !hour_part.bytes().all(|byte| byte.is_ascii_digit())
        || minute_part.len() != 2
        || !minute_part.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour: u32 = hour_part.parse().ok()?;
    let minute: u32 = minute_part.parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some(format!("{hour:02}:{minute:02}"))
}

pub fn format_time_from_date<T: Timelike>(
    date: T,
    locale: Locale,
    time_format: TimeFormatPreference,
) -> String {
    let value = format!("{:02}:{:02}", date.hour(), date.minute());
    format_time_value(Some(&value), locale, time_format)
}

#[cfg(test)]
mod tests {
    use super::normalize_time_input;

    #[test]
    fn normalize_time_input_accepts_single_or_double_digit_hours() {
        assert_eq!(normalize_time_input("9:05").as_deref(), Some("09:05"));
        assert_eq!(normalize_time_input(" 23:59 ").as_deref(), Some("23:59"));
        assert_eq!(normalize_time_input("00:00").as_deref(), Some("00:00"));
    }

    #[test]
    fn normalize_time_input_rejects_invalid_values() {
        assert_eq!(normalize_time_input(""), None);
        assert_eq!(normalize_time_input("24:00"), None);
        assert_eq!(normalize_time_input("12:60"), None);
        assert_eq!(normalize_time_input("12:5"), None);
        assert_eq!(normalize_time_input("noon"), None);
    }
}
