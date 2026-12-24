use chrono::Datelike;

use super::{DateFieldOrder, DateMonthStyle, format_full_date, format_month_day, month_label};
use crate::logic::date_key::parse_date_key;
use crate::logic::i18n::Locale;

fn parsed(date_key: &str) -> chrono::NaiveDate {
    parse_date_key(date_key).expect("valid date key")
}

pub fn format_week_range(
    start_key: &str,
    end_key: &str,
    locale: Locale,
    date_order: DateFieldOrder,
) -> String {
    let start = parsed(start_key);
    let end = parsed(end_key);
    let start_full = format_full_date(start_key, locale, date_order, DateMonthStyle::Short);
    let end_full = format_full_date(end_key, locale, date_order, DateMonthStyle::Short);

    if start.year() != end.year() {
        return format!("{start_full} – {end_full}");
    }

    if locale == Locale::Zh {
        return format_week_range_zh(start, end, start_key, end_key, date_order);
    }

    let start_month = month_label(start.month(), Locale::En, DateMonthStyle::Short);
    let end_month = month_label(end.month(), Locale::En, DateMonthStyle::Short);
    match date_order {
        DateFieldOrder::Ymd => {
            if start.month() != end.month() {
                format!(
                    "{} {start_month} {} – {end_month} {}",
                    start.year(),
                    start.day(),
                    end.day()
                )
            } else {
                format!(
                    "{} {start_month} {} – {}",
                    start.year(),
                    start.day(),
                    end.day()
                )
            }
        }
        DateFieldOrder::Dmy => {
            if start.month() != end.month() {
                format!(
                    "{} {start_month} – {} {end_month} {}",
                    start.day(),
                    end.day(),
                    start.year()
                )
            } else {
                format!(
                    "{} – {} {start_month} {}",
                    start.day(),
                    end.day(),
                    start.year()
                )
            }
        }
        DateFieldOrder::Mdy => {
            if start.month() != end.month() {
                format!(
                    "{} – {}, {}",
                    format_month_day(
                        start_key,
                        Locale::En,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    format_month_day(
                        end_key,
                        Locale::En,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    start.year()
                )
            } else {
                format!(
                    "{} – {}, {}",
                    format_month_day(
                        start_key,
                        Locale::En,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    end.day(),
                    start.year()
                )
            }
        }
    }
}

fn format_week_range_zh(
    start: chrono::NaiveDate,
    end: chrono::NaiveDate,
    start_key: &str,
    end_key: &str,
    date_order: DateFieldOrder,
) -> String {
    match date_order {
        DateFieldOrder::Mdy => {
            if start.month() != end.month() {
                format!(
                    "{} – {}, {}",
                    format_month_day(
                        start_key,
                        Locale::Zh,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    format_month_day(
                        end_key,
                        Locale::Zh,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    start.year()
                )
            } else {
                format!(
                    "{} – {}日, {}",
                    format_month_day(
                        start_key,
                        Locale::Zh,
                        DateFieldOrder::Mdy,
                        DateMonthStyle::Short
                    ),
                    end.day(),
                    start.year()
                )
            }
        }
        DateFieldOrder::Dmy => {
            if start.month() != end.month() {
                format!(
                    "{}日 {}月 – {}日 {}月 {}",
                    start.day(),
                    start.month(),
                    end.day(),
                    end.month(),
                    start.year()
                )
            } else {
                format!(
                    "{}日 – {}日 {}月 {}",
                    start.day(),
                    end.day(),
                    start.month(),
                    start.year()
                )
            }
        }
        DateFieldOrder::Ymd => {
            if start.month() != end.month() {
                format!(
                    "{}年{}月{}日 – {}月{}日",
                    start.year(),
                    start.month(),
                    start.day(),
                    end.month(),
                    end.day()
                )
            } else {
                format!(
                    "{}年{}月{}日 – {}日",
                    start.year(),
                    start.month(),
                    start.day(),
                    end.day()
                )
            }
        }
    }
}
