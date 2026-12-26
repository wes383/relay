//! Absolute English date forms: ISO, `M/D`, `Dec 31`, `31 December`.

use chrono::NaiveDate;

use super::date_common::next_annual_date;
use super::numbers::{parse_ascii_u32, parse_ordinal};
use super::scan::{
    boundary_after, boundary_before, digit_boundary_after, digit_boundary_before, skip_spaces,
    starts_with_ci,
};
use super::types::Env;

const MONTHS: &[(&str, u32)] = &[
    ("september", 9),
    ("december", 12),
    ("november", 11),
    ("february", 2),
    ("august", 8),
    ("january", 1),
    ("october", 10),
    ("march", 3),
    ("sept", 9),
    ("april", 4),
    ("june", 6),
    ("july", 7),
    ("jan", 1),
    ("feb", 2),
    ("mar", 3),
    ("apr", 4),
    ("may", 5),
    ("jun", 6),
    ("jul", 7),
    ("aug", 8),
    ("sep", 9),
    ("oct", 10),
    ("nov", 11),
    ("dec", 12),
];

/// A parsed month/day (optionally with explicit year) before resolution.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MonthDayMatch {
    pub end: usize,
    pub month: u32,
    pub day: u32,
    pub year: Option<i32>,
}

/// Match an English month name, returning `(end, month)`; consumes a trailing dot.
pub(crate) fn match_month_name(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    if !boundary_before(chars, pos) {
        return None;
    }
    for (name, month) in MONTHS {
        if starts_with_ci(chars, pos, name) {
            let mut end = pos + name.chars().count();
            if !boundary_after(chars, end) {
                continue;
            }
            if chars.get(end) == Some(&'.') {
                end += 1;
            }
            return Some((end, *month));
        }
    }
    None
}

fn parse_day_number(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    if let Some((day, end)) = parse_ordinal(chars, pos) {
        return (1..=31).contains(&day).then_some((day, end));
    }
    let (day, end) = parse_ascii_u32(chars, pos, 2)?;
    (1..=31).contains(&day).then_some((day, end))
}

fn parse_year_suffix(chars: &[char], pos: usize) -> (usize, Option<i32>) {
    let mut index = skip_spaces(chars, pos);
    if chars.get(index) == Some(&',') {
        index = skip_spaces(chars, index + 1);
    }
    if !digit_boundary_before(chars, index) {
        return (pos, None);
    }
    if let Some((year, end)) = parse_ascii_u32(chars, index, 4)
        && end - index == 4
        && boundary_after(chars, end)
    {
        return (end, i32::try_from(year).ok());
    }
    (pos, None)
}

/// Parse `Dec 31`, `December 31st, 2026`, `Dec. 31`.
pub(crate) fn parse_month_day(chars: &[char], pos: usize) -> Option<MonthDayMatch> {
    let (after_month, month) = match_month_name(chars, pos)?;
    let day_start = skip_spaces(chars, after_month);
    if day_start == after_month {
        return None;
    }
    let (day, after_day) = parse_day_number(chars, day_start)?;
    if !digit_boundary_after(chars, after_day) {
        return None;
    }
    let (end, year) = parse_year_suffix(chars, after_day);
    Some(MonthDayMatch {
        end,
        month,
        day,
        year,
    })
}

/// Parse `31 Dec`, `31st December 2026`.
pub(crate) fn parse_day_month(chars: &[char], pos: usize) -> Option<MonthDayMatch> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    let (day, after_day) = parse_day_number(chars, pos)?;
    let after_space = skip_spaces(chars, after_day);
    if after_space == after_day {
        return None;
    }
    let (after_month, month) = match_month_name(chars, after_space)?;
    let (end, year) = parse_year_suffix(chars, after_month);
    Some(MonthDayMatch {
        end,
        month,
        day,
        year,
    })
}

/// Resolve a `MonthDayMatch` to a concrete date.
pub(crate) fn resolve_month_day(found: MonthDayMatch, env: &Env) -> Option<(usize, NaiveDate)> {
    let date = match found.year {
        Some(year) => NaiveDate::from_ymd_opt(year, found.month, found.day)?,
        None => next_annual_date(env.today, found.month, found.day)?,
    };
    Some((found.end, date))
}

/// Match an absolute English date starting at `pos`.
pub(crate) fn match_abs(chars: &[char], pos: usize, env: &Env) -> Option<(usize, NaiveDate)> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    if let Some(found) = match_iso(chars, pos) {
        return Some(found);
    }
    if let Some(found) = match_numeric(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = parse_month_day(chars, pos) {
        return resolve_month_day(found, env);
    }
    if let Some(found) = parse_day_month(chars, pos) {
        return resolve_month_day(found, env);
    }
    None
}

fn match_iso(chars: &[char], pos: usize) -> Option<(usize, NaiveDate)> {
    if pos + 4 > chars.len() || !chars[pos..pos + 4].iter().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let year: i32 = chars[pos..pos + 4]
        .iter()
        .collect::<String>()
        .parse()
        .ok()?;
    let sep = *chars.get(pos + 4)?;
    if sep != '-' && sep != '/' {
        return None;
    }
    let (month, month_end) = parse_ascii_u32(chars, pos + 5, 2)?;
    if chars.get(month_end) != Some(&sep) {
        return None;
    }
    let (day, end) = parse_ascii_u32(chars, month_end + 1, 2)?;
    if !digit_boundary_after(chars, end) {
        return None;
    }
    Some((end, NaiveDate::from_ymd_opt(year, month, day)?))
}

fn match_numeric(chars: &[char], pos: usize, env: &Env) -> Option<(usize, NaiveDate)> {
    let (month, month_end) = parse_ascii_u32(chars, pos, 2)?;
    if !(1..=12).contains(&month) || chars.get(month_end) != Some(&'/') {
        return None;
    }
    let (day, day_end) = parse_ascii_u32(chars, month_end + 1, 2)?;
    if day == 0 || day > 31 || !digit_boundary_after(chars, day_end) {
        return None;
    }
    let mut end = day_end;
    let mut year = None;
    if chars.get(day_end) == Some(&'/') {
        let (parsed_year, year_end) = parse_ascii_u32(chars, day_end + 1, 4)?;
        if year_end - (day_end + 1) != 4 || !boundary_after(chars, year_end) {
            return None;
        }
        year = Some(i32::try_from(parsed_year).ok()?);
        end = year_end;
    }
    let date = match year {
        Some(year) => NaiveDate::from_ymd_opt(year, month, day)?,
        None => next_annual_date(env.today, month, day)?,
    };
    Some((end, date))
}
