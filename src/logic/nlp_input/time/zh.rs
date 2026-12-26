//! Chinese clock-time matchers: day periods, `N点`/`N点X分`, and `HH:MM`.

use super::super::numbers::{cn_digit, parse_ascii_u32, parse_number};
use super::super::scan::{digit_boundary_before, is_cjk, skip_spaces, starts_with_ci};
use super::super::types::{DayPeriod, TimeMatch};
use super::{apply_period, zh_bare_hour};
fn match_zh_period(chars: &[char], pos: usize) -> Option<(usize, DayPeriod)> {
    let options: &[(&str, DayPeriod)] = &[
        ("凌晨", DayPeriod::Morning),
        ("早上", DayPeriod::Morning),
        ("早晨", DayPeriod::Morning),
        ("上午", DayPeriod::Morning),
        ("中午", DayPeriod::Noon),
        ("下午", DayPeriod::Afternoon),
        ("傍晚", DayPeriod::Evening),
        ("晚上", DayPeriod::Evening),
        ("午夜", DayPeriod::Morning),
        ("半夜", DayPeriod::Morning),
        ("夜里", DayPeriod::Evening),
        ("夜间", DayPeriod::Evening),
        ("早", DayPeriod::Morning),
        ("晚", DayPeriod::Evening),
    ];
    for (word, period) in options {
        if starts_with_ci(chars, pos, word) {
            return Some((pos + word.chars().count(), *period));
        }
    }
    None
}

fn match_zh_clock_body(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
) -> Option<(usize, u32, Option<DayPeriod>)> {
    let (explicit, idx) = match match_zh_period(chars, pos) {
        Some((end, period)) => (Some(period), skip_spaces(chars, end)),
        None => (None, pos),
    };
    if idx < chars.len()
        && chars[idx].is_ascii_digit()
        && idx > 0
        && chars[idx - 1].is_ascii_digit()
    {
        return None;
    }
    let period_used = explicit.or(default_period);
    if let Some(found) = match_zh_colon(chars, idx, period_used) {
        let (end, minutes) = found;
        return Some((end, minutes, explicit.or(default_period)));
    }
    let (hour, mut end) = parse_number(chars, idx)?;
    if hour > 23 {
        return None;
    }
    let unit = *chars.get(end)?;
    if unit != '点' && unit != '时' {
        return None;
    }
    end += 1;
    if unit == '时' && chars.get(end) == Some(&'间') {
        return None;
    }
    if unit == '点' && chars.get(end) == Some(&'钟') {
        end += 1;
    }
    let mut minutes = 0u32;
    if chars.get(end) == Some(&'半') {
        minutes = 30;
        end += 1;
    } else if starts_with_ci(chars, end, "一刻") {
        minutes = 15;
        end += 2;
    } else if starts_with_ci(chars, end, "三刻") {
        minutes = 45;
        end += 2;
    } else if chars.get(end) == Some(&'零')
        && chars.get(end + 1).and_then(|ch| cn_digit(*ch)).is_some()
    {
        minutes = chars.get(end + 1).and_then(|ch| cn_digit(*ch))?;
        end += 2;
    } else if let Some((value, value_end)) = parse_number(chars, end)
        && value <= 59
    {
        minutes = value;
        end = value_end;
        if chars.get(end) == Some(&'分') {
            end += 1;
        }
    }
    if chars.get(end) == Some(&'整') {
        end += 1;
    }
    if end < chars.len() && chars[end].is_ascii_digit() {
        return None;
    }
    let minutes_total = match period_used {
        Some(period) => apply_period(hour, minutes, period)?,
        None if unit == '时' => hour * 60 + minutes,
        None => zh_bare_hour(hour, minutes)?,
    };
    Some((end, minutes_total, period_used))
}

fn match_zh_colon(chars: &[char], pos: usize, period: Option<DayPeriod>) -> Option<(usize, u32)> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    let (hour, after_hour) = parse_ascii_u32(chars, pos, 2)?;
    if !matches!(chars.get(after_hour), Some(':' | '：')) {
        return None;
    }
    if after_hour - pos != 2 && after_hour - pos != 1 {
        return None;
    }
    let after_colon = after_hour + 1;
    if after_colon + 2 > chars.len()
        || !chars[after_colon].is_ascii_digit()
        || !chars[after_colon + 1].is_ascii_digit()
    {
        return None;
    }
    let minute = (chars[after_colon].to_digit(10)? * 10) + chars[after_colon + 1].to_digit(10)?;
    if minute > 59 || hour > 23 {
        return None;
    }
    let end = after_colon + 2;
    if end < chars.len() && chars[end].is_ascii_digit() {
        return None;
    }
    if chars.get(end).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let minutes = match period {
        Some(p) => apply_period(hour, minute, p)?,
        None => hour * 60 + minute,
    };
    Some((end, minutes))
}

pub(super) fn match_zh_clock_full(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
) -> Option<TimeMatch> {
    let (mut end, minutes, period_used) = match_zh_clock_body(chars, pos, default_period)?;
    // Optional clock range: keep start time, consume the whole range.
    let after = skip_spaces(chars, end);
    if let Some(sep_len) = zh_range_separator(chars, after) {
        let second_pos = skip_spaces(chars, after + sep_len);
        if let Some((second_end, _, _)) = match_zh_clock_body(chars, second_pos, period_used) {
            end = second_end;
        }
    }
    // Optional `前/之前/以前` suffix.
    if let Some(next) = match_zh_time_suffix_end(chars, end) {
        end = next;
    }
    Some(TimeMatch { end, minutes })
}

/// Consume a Chinese `前/之前/以前` suffix, allowing a separating space for
/// the longer forms and guarding `前` against CJK compounds (`前方`, `前面`).
pub(super) fn match_zh_time_suffix_end(chars: &[char], end: usize) -> Option<usize> {
    for suffix in ["之前", "以前", "前"] {
        if starts_with_ci(chars, end, suffix) {
            return Some(end + suffix.chars().count());
        }
    }
    let spaced = skip_spaces(chars, end);
    if spaced == end {
        return None;
    }
    for suffix in ["之前", "以前"] {
        if starts_with_ci(chars, spaced, suffix) {
            return Some(spaced + suffix.chars().count());
        }
    }
    if starts_with_ci(chars, spaced, "前") {
        let after = spaced + 1;
        let next_is_cjk = chars.get(after).is_some_and(|ch| is_cjk(*ch));
        if !next_is_cjk {
            return Some(after);
        }
    }
    None
}

fn zh_range_separator(chars: &[char], pos: usize) -> Option<usize> {
    let ch = *chars.get(pos)?;
    (matches!(ch, '到' | '至' | '-' | '–' | '—' | '~')).then_some(1)
}
