//! Calendar display formatting (from `date-format.ts`).
//!
//! Field order is controlled by `DateFieldOrder`; month/weekday names follow
//! the interface locale. All date keys are strict local `YYYY-MM-DD` strings.

mod week;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::logic::date_key::{parse_date_key, weekday_sunday_zero};
use crate::logic::i18n::{Locale, primary_language, split_language_region};
use crate::logic::week_start::WeekStart;

pub use week::format_week_range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateFieldOrder {
    #[serde(rename = "YMD")]
    Ymd,
    #[serde(rename = "MDY")]
    Mdy,
    #[serde(rename = "DMY")]
    Dmy,
}

impl DateFieldOrder {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ymd => "YMD",
            Self::Mdy => "MDY",
            Self::Dmy => "DMY",
        }
    }
}

pub type DateFormatPreference = DateFieldOrder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateMonthStyle {
    Short,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateWeekdayStyle {
    Short,
    Long,
}

pub const DATE_FORMAT_PREFERENCES: [DateFormatPreference; 3] = [
    DateFieldOrder::Ymd,
    DateFieldOrder::Mdy,
    DateFieldOrder::Dmy,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DateWithWeekdayOptions {
    pub weekday: Option<DateWeekdayStyle>,
    pub month: Option<DateMonthStyle>,
    pub include_year: Option<bool>,
}

const MONTH_SHORT_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTH_LONG_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAY_SHORT_ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
const WEEKDAY_LONG_ZH: [&str; 7] = [
    "星期日",
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
];
const WEEKDAY_SHORT_EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAY_LONG_EN: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

pub fn normalize_date_format(value: Option<&str>) -> Option<DateFormatPreference> {
    match value {
        Some("YMD") => Some(DateFieldOrder::Ymd),
        Some("MDY") => Some(DateFieldOrder::Mdy),
        Some("DMY") => Some(DateFieldOrder::Dmy),
        _ => None,
    }
}

pub fn default_date_order_for_locale(locale: Locale) -> DateFieldOrder {
    match locale {
        Locale::Zh => DateFieldOrder::Ymd,
        Locale::En => DateFieldOrder::Mdy,
    }
}

/// Hand-written subset of `Intl.DateTimeFormat#formatToParts` field order.
pub fn detect_date_order_from_languages<S: AsRef<str>>(languages: &[S]) -> DateFieldOrder {
    let Some(primary) = primary_language(languages) else {
        return DateFieldOrder::Mdy;
    };
    let (language, regions) = split_language_region(&primary);
    let has = |region: &str| regions.contains(&region);

    match language {
        "zh" => {
            if has("hk") || has("mo") {
                DateFieldOrder::Dmy
            } else {
                DateFieldOrder::Ymd
            }
        }
        "ja" | "ko" | "sv" => DateFieldOrder::Ymd,
        "en" => {
            if has("ca") || has("za") {
                DateFieldOrder::Ymd
            } else if has("gb") || has("au") || has("nz") || has("ie") || has("in") || has("sg") {
                DateFieldOrder::Dmy
            } else {
                DateFieldOrder::Mdy
            }
        }
        "fr" => {
            if has("ca") {
                DateFieldOrder::Ymd
            } else {
                DateFieldOrder::Dmy
            }
        }
        "de" | "es" | "it" | "pt" | "nl" | "ru" | "pl" | "tr" | "ar" | "he" => DateFieldOrder::Dmy,
        _ => DateFieldOrder::Mdy,
    }
}

pub(crate) fn month_label(month: u32, locale: Locale, style: DateMonthStyle) -> String {
    if locale == Locale::Zh {
        return format!("{month}月");
    }
    let index = (month as usize).saturating_sub(1);
    match style {
        DateMonthStyle::Short => MONTH_SHORT_EN[index].to_string(),
        DateMonthStyle::Long => MONTH_LONG_EN[index].to_string(),
    }
}

fn parsed(date_key: &str) -> NaiveDate {
    parse_date_key(date_key).expect("valid date key")
}

pub fn format_weekday_short(date: NaiveDate, locale: Locale) -> String {
    let index = weekday_sunday_zero(date) as usize;
    match locale {
        Locale::Zh => WEEKDAY_SHORT_ZH[index],
        Locale::En => WEEKDAY_SHORT_EN[index],
    }
    .to_string()
}

pub fn format_weekday_long(date: NaiveDate, locale: Locale) -> String {
    let index = weekday_sunday_zero(date) as usize;
    match locale {
        Locale::Zh => WEEKDAY_LONG_ZH[index],
        Locale::En => WEEKDAY_LONG_EN[index],
    }
    .to_string()
}

pub fn get_weekday_header_labels(locale: Locale, week_start: WeekStart) -> Vec<String> {
    (0..7)
        .map(|index| {
            let weekday = (week_start.value() + index) % 7;
            let date = NaiveDate::from_ymd_opt(2026, 1, 4 + weekday as u32).expect("valid date");
            format_weekday_short(date, locale)
        })
        .collect()
}

pub fn format_month_day(
    date_key: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
    let date = parsed(date_key);
    let (month, day) = (date.month(), date.day());
    if locale == Locale::Zh {
        return if date_order == DateFieldOrder::Dmy {
            format!("{day}日 {month}月")
        } else {
            format!("{month}月{day}日")
        };
    }
    let label = month_label(month, locale, month_style);
    if date_order == DateFieldOrder::Dmy {
        format!("{day} {label}")
    } else {
        format!("{label} {day}")
    }
}

pub fn format_full_date(
    date_key: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
    let date = parsed(date_key);
    let (year, month, day) = (date.year(), date.month(), date.day());
    if locale == Locale::Zh {
        return match date_order {
            DateFieldOrder::Ymd => format!("{year}年{month}月{day}日"),
            DateFieldOrder::Mdy => format!("{month}月{day}日, {year}"),
            DateFieldOrder::Dmy => format!("{day}日 {month}月 {year}"),
        };
    }
    let label = month_label(month, locale, month_style);
    match date_order {
        DateFieldOrder::Dmy => format!("{day} {label} {year}"),
        DateFieldOrder::Ymd => format!("{year} {label} {day}"),
        DateFieldOrder::Mdy => format!("{label} {day}, {year}"),
    }
}

pub fn format_date_with_optional_year(
    date_key: &str,
    reference_key: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
    let date = parsed(date_key);
    let reference = parsed(reference_key);
    if date.year() == reference.year() {
        format_month_day(date_key, locale, date_order, month_style)
    } else {
        format_full_date(date_key, locale, date_order, month_style)
    }
}

pub fn format_month_year(date_key: &str, locale: Locale, month_style: DateMonthStyle) -> String {
    let date = parsed(date_key);
    let (year, month) = (date.year(), date.month());
    if locale == Locale::Zh {
        format!("{year}年{month}月")
    } else {
        format!("{} {year}", month_label(month, locale, month_style))
    }
}

pub fn format_date_with_weekday(
    date_key: &str,
    locale: Locale,
    date_order: DateFieldOrder,
    options: DateWithWeekdayOptions,
) -> String {
    let date = parsed(date_key);
    let month_style = options.month.unwrap_or(DateMonthStyle::Short);
    let include_year = options.include_year.unwrap_or(false);
    let weekday_style = options.weekday.unwrap_or(match locale {
        Locale::Zh => DateWeekdayStyle::Long,
        Locale::En => DateWeekdayStyle::Short,
    });

    let date_label = if include_year {
        format_full_date(date_key, locale, date_order, month_style)
    } else {
        format_month_day(date_key, locale, date_order, month_style)
    };
    let weekday_label = match weekday_style {
        DateWeekdayStyle::Long => format_weekday_long(date, locale),
        DateWeekdayStyle::Short => format_weekday_short(date, locale),
    };
    match locale {
        Locale::Zh => format!("{date_label} {weekday_label}"),
        Locale::En => format!("{weekday_label}, {date_label}"),
    }
}
