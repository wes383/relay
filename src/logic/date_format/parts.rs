//! Date formatting from pre-parsed `NaiveDate` values to avoid repeated string parsing.

use chrono::{Datelike, NaiveDate};

use super::{DateFieldOrder, DateMonthStyle, Locale, month_label};

pub(crate) fn format_month_day_on(
    date: NaiveDate,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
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

pub(crate) fn format_full_date_on(
    date: NaiveDate,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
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

pub(crate) fn format_date_with_optional_year_on(
    date: NaiveDate,
    reference: NaiveDate,
    locale: Locale,
    date_order: DateFieldOrder,
    month_style: DateMonthStyle,
) -> String {
    if date.year() == reference.year() {
        format_month_day_on(date, locale, date_order, month_style)
    } else {
        format_full_date_on(date, locale, date_order, month_style)
    }
}
