//! Absolute Chinese date forms: ISO, `YYYY年M月D日`, `M月D日`, month-relative days.

use chrono::{Datelike, NaiveDate};

use super::date_common::{days_in_month, first_of_month_after, next_annual_date};
use super::numbers::parse_number;
use super::scan::{digit_boundary_after, digit_boundary_before};
use super::types::Env;

/// Match an absolute date expression starting at char index `pos`.
pub(crate) fn match_abs(chars: &[char], pos: usize, env: &Env) -> Option<(usize, NaiveDate)> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    if let Some(found) = match_iso(chars, pos) {
        return Some(found);
    }
    if let Some(found) = match_explicit_year(chars, pos) {
        return Some(found);
    }
    if let Some(found) = match_month_day(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_relative_month(chars, pos, env) {
        return Some(found);
    }
    None
}

fn parse_exact_digits(chars: &[char], pos: usize, count: usize) -> Option<i32> {
    if pos + count > chars.len() {
        return None;
    }
    let slice = &chars[pos..pos + count];
    if !slice.iter().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    slice.iter().collect::<String>().parse().ok()
}

/// `YYYY-MM-DD` or `YYYY/MM/DD`.
fn match_iso(chars: &[char], pos: usize) -> Option<(usize, NaiveDate)> {
    let year = parse_exact_digits(chars, pos, 4)?;
    let sep = *chars.get(pos + 4)?;
    if sep != '-' && sep != '/' {
        return None;
    }
    let (month, month_end) = super::numbers::parse_ascii_u32(chars, pos + 5, 2)?;
    if chars.get(month_end) != Some(&sep) {
        return None;
    }
    let (day, end) = super::numbers::parse_ascii_u32(chars, month_end + 1, 2)?;
    if !digit_boundary_after(chars, end) {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    Some((end, date))
}

/// `YYYY年M月D日` with optional `日/号`.
fn match_explicit_year(chars: &[char], pos: usize) -> Option<(usize, NaiveDate)> {
    let year = parse_exact_digits(chars, pos, 4)?;
    if chars.get(pos + 4) != Some(&'年') {
        return None;
    }
    let (month, month_end) = parse_number(chars, pos + 5)?;
    if chars.get(month_end) != Some(&'月') {
        return None;
    }
    let (day, mut end) = parse_number(chars, month_end + 1)?;
    if matches!(chars.get(end), Some('日' | '号')) {
        end += 1;
    }
    if !digit_boundary_after(chars, end) {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    Some((end, date))
}

/// `M月D日/号` with optional trailing `日/号`; year-less dates roll forward.
fn match_month_day(chars: &[char], pos: usize, env: &Env) -> Option<(usize, NaiveDate)> {
    let (month, month_end) = parse_number(chars, pos)?;
    if !(1..=12).contains(&month) || chars.get(month_end) != Some(&'月') {
        return None;
    }
    let (day, mut end) = parse_number(chars, month_end + 1)?;
    if day == 0 || day > 31 {
        return None;
    }
    if matches!(chars.get(end), Some('日' | '号')) {
        end += 1;
    }
    if !digit_boundary_after(chars, end) {
        return None;
    }
    let date = next_annual_date(env.today, month, day)?;
    Some((end, date))
}

/// `下个月5号`, `本月25日`, `这个月3号`.
fn match_relative_month(chars: &[char], pos: usize, env: &Env) -> Option<(usize, NaiveDate)> {
    let (offset, after_prefix) = if super::scan::starts_with_ci(chars, pos, "下个月") {
        (1i64, pos + 3)
    } else if super::scan::starts_with_ci(chars, pos, "下月") {
        (1, pos + 2)
    } else if super::scan::starts_with_ci(chars, pos, "这个月") {
        (0, pos + 3)
    } else if super::scan::starts_with_ci(chars, pos, "本月") {
        (0, pos + 2)
    } else {
        return None;
    };
    let (day, day_end) = parse_number(chars, after_prefix)?;
    if !matches!(chars.get(day_end), Some('号' | '日')) {
        return None;
    }
    let target = first_of_month_after(env.today, offset);
    if day == 0 || day > days_in_month(target.year(), target.month()) {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(target.year(), target.month(), day)?;
    Some((day_end + 1, date))
}
