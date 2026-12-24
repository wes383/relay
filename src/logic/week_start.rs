//! First day of week detection (from `week-start.ts`).

use serde::{Deserialize, Serialize};

use crate::logic::i18n::{primary_language, split_language_region};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekStart {
    Sunday = 0,
    Monday = 1,
    Saturday = 6,
}

impl WeekStart {
    pub const fn value(self) -> u8 {
        self as u8
    }

    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Sunday),
            1 => Some(Self::Monday),
            6 => Some(Self::Saturday),
            _ => None,
        }
    }
}

pub const DEFAULT_WEEK_START: WeekStart = WeekStart::Monday;

pub const WEEK_START_OPTIONS: [WeekStart; 3] =
    [WeekStart::Sunday, WeekStart::Monday, WeekStart::Saturday];

/// Accepts numeric strings / numbers represented as `0`, `1`, `6`.
pub fn normalize_week_start(value: Option<&str>) -> Option<WeekStart> {
    let text = value?.trim();
    if text.is_empty() {
        return None;
    }
    let parsed: u8 = text.parse().ok()?;
    WeekStart::from_value(parsed)
}

/// Hand-written subset of `Intl.Locale#weekInfo` covering common locales.
/// `firstDay` mapping: Sunday = 0, Saturday = 6, otherwise Monday = 1.
pub fn detect_week_start_from_languages<S: AsRef<str>>(languages: &[S]) -> WeekStart {
    let Some(primary) = primary_language(languages) else {
        return DEFAULT_WEEK_START;
    };
    let (language, regions) = split_language_region(&primary);
    let has = |region: &str| regions.contains(&region);

    match language {
        "ja" | "ko" | "he" | "ar" | "pt" => WeekStart::Sunday,
        "zh" => {
            if has("tw") || has("hk") || has("mo") || has("sg") {
                WeekStart::Sunday
            } else {
                WeekStart::Monday
            }
        }
        "en" => {
            if has("gb") || has("au") || has("nz") || has("ie") {
                WeekStart::Monday
            } else {
                WeekStart::Sunday
            }
        }
        "fr" => {
            if has("ca") {
                WeekStart::Sunday
            } else {
                WeekStart::Monday
            }
        }
        "es" => {
            if has("mx") {
                WeekStart::Sunday
            } else {
                WeekStart::Monday
            }
        }
        _ => DEFAULT_WEEK_START,
    }
}
