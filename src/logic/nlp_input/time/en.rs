//! English clock-time matchers: `5pm`, `5:30 pm`, `5 o'clock`, and time ranges.

use super::super::numbers::parse_ascii_u32;
use super::super::scan::{
    boundary_after, digit_boundary_before, match_word_ci, require_space, skip_spaces,
    starts_with_ci,
};
use super::super::types::{DayPeriod, TimeMatch};
use super::zh::match_zh_time_suffix_end;
use super::{apply_period, resolve_ampm};
fn match_en_clock_core(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
    at_prefixed: bool,
) -> Option<(usize, u32, Option<bool>)> {
    let (hour, after_hour) = parse_ascii_u32(chars, pos, 2)?;
    if !digit_boundary_before(chars, pos) || hour > 23 {
        return None;
    }
    if chars.get(after_hour) == Some(&':') {
        let mins_start = after_hour + 1;
        if mins_start + 2 > chars.len()
            || !chars[mins_start].is_ascii_digit()
            || !chars[mins_start + 1].is_ascii_digit()
        {
            return None;
        }
        let minute = chars[mins_start].to_digit(10)? * 10 + chars[mins_start + 1].to_digit(10)?;
        if minute > 59 {
            return None;
        }
        let mut end = mins_start + 2;
        if end < chars.len() && chars[end].is_ascii_digit() {
            return None;
        }
        let (ampm_end, ampm) = match_en_ampm_suffix(chars, end);
        end = ampm_end;
        let minutes = if let Some(pm) = ampm {
            resolve_ampm(hour, minute, pm)?
        } else if hour <= 12 {
            match default_period {
                Some(period) => apply_period(hour, minute, period)?,
                None => hour * 60 + minute,
            }
        } else {
            hour * 60 + minute
        };
        return Some((end, minutes, ampm));
    }
    let (ampm_end, ampm) = match_en_ampm_suffix(chars, after_hour);
    if ampm.is_some() {
        let minutes = resolve_ampm(hour, 0, ampm?)?;
        return Some((ampm_end, minutes, ampm));
    }
    // `5 o'clock`, optional am/pm after it.
    let spaced = skip_spaces(chars, after_hour);
    if let Some(after_oclock) = match_oclock(chars, spaced) {
        let (end, ampm) = match_en_ampm_suffix(chars, after_oclock);
        if !(1..=12).contains(&hour) && ampm.is_none() {
            return None;
        }
        let minutes = if let Some(pm) = ampm {
            resolve_ampm(hour, 0, pm)?
        } else if let Some(period) = default_period {
            apply_period(hour, 0, period)?
        } else {
            hour * 60
        };
        return Some((end, minutes, ampm));
    }
    if !at_prefixed {
        return None;
    }
    if !boundary_after(chars, after_hour) {
        return None;
    }
    let minutes = match default_period {
        Some(period) => apply_period(hour, 0, period)?,
        None => hour * 60,
    };
    Some((after_hour, minutes, None))
}

fn match_oclock(chars: &[char], pos: usize) -> Option<usize> {
    let ch = *chars.get(pos)?;
    if ch != 'o' && ch != 'O' {
        return None;
    }
    let mut index = pos + 1;
    if matches!(chars.get(index), Some('\'' | '’')) {
        index += 1;
    }
    if !starts_with_ci(chars, index, "clock") {
        return None;
    }
    let end = index + 5;
    boundary_after(chars, end).then_some(end)
}

fn match_en_ampm_suffix(chars: &[char], pos: usize) -> (usize, Option<bool>) {
    let after_space = skip_spaces(chars, pos);
    for (word, pm) in [("a.m.", false), ("p.m.", true), ("am", false), ("pm", true)] {
        if starts_with_ci(chars, after_space, word) {
            let end = after_space + word.chars().count();
            let punct_end = word.ends_with('.');
            if punct_end || boundary_after(chars, end) {
                return (end, Some(pm));
            }
        }
    }
    (pos, None)
}

fn match_en_bare_range(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
) -> Option<TimeMatch> {
    let (first_hour, after_first) = parse_ascii_u32(chars, pos, 2)?;
    if !digit_boundary_before(chars, pos) || first_hour > 12 {
        return None;
    }
    let after_spaces = skip_spaces(chars, after_first);
    let after_sep = match_en_range_separator(chars, after_spaces)?;
    let second_pos = skip_spaces(chars, after_sep);
    let (second_end, _, second_ampm) = match_en_clock_core(chars, second_pos, None, false)?;
    second_ampm?;
    if !(1..=12).contains(&first_hour) {
        return None;
    }
    let minutes = resolve_ampm(first_hour, 0, second_ampm?)?;
    let _ = default_period;
    Some(TimeMatch {
        end: second_end,
        minutes,
    })
}

fn match_en_range_separator(chars: &[char], pos: usize) -> Option<usize> {
    let ch = *chars.get(pos)?;
    if matches!(ch, '-' | '–' | '—' | '~') {
        return Some(pos + 1);
    }
    let end = match_word_ci(chars, pos, "to")?;
    require_space(chars, end)
}

pub(super) fn match_en_clock_full(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
    at_prefixed: bool,
) -> Option<TimeMatch> {
    if let Some(found) = match_en_bare_range(chars, pos, default_period) {
        return Some(found);
    }
    let (mut end, mut minutes, first_ampm) =
        match_en_clock_core(chars, pos, default_period, at_prefixed)?;
    let after = skip_spaces(chars, end);
    if let Some(after_sep) = match_en_range_separator(chars, after) {
        let second_pos = skip_spaces(chars, after_sep);
        if let Some((second_end, _, second_ampm)) =
            match_en_clock_core(chars, second_pos, None, false)
        {
            if first_ampm.is_none()
                && let Some(pm) = second_ampm
                && let Some((hour, after_hour)) = parse_ascii_u32(chars, pos, 2)
                && chars.get(after_hour) == Some(&':')
                && after_hour + 3 <= chars.len()
            {
                let minute = chars[after_hour + 1]
                    .to_digit(10)
                    .zip(chars[after_hour + 2].to_digit(10))
                    .map(|(tens, ones)| tens * 10 + ones);
                if let Some(minute) = minute
                    && (1..=12).contains(&hour)
                {
                    minutes = resolve_ampm(hour, minute, pm)?;
                }
            }
            end = second_end;
        }
    }
    if let Some(next) = match_zh_time_suffix_end(chars, end) {
        end = next;
    }
    Some(TimeMatch { end, minutes })
}
