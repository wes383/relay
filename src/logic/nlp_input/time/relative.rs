//! Relative durations: `2小时后`, `30分钟后`, `in 2 hours`, `2 hours from now`.

use super::super::numbers::{parse_en_number, parse_number};
use super::super::scan::{digit_boundary_before, match_word_ci, require_space, starts_with_ci};
use super::super::types::Env;
/// Relative durations: `2小时后`, `30分钟后`, `in 2 hours`, `in 30 minutes`.
/// Returns `(end, minutes_from_now)`.
pub(crate) fn match_relative_hours(chars: &[char], pos: usize, env: &Env) -> Option<(usize, u32)> {
    let _ = env;
    if let Some(found) = match_zh_relative_hours(chars, pos) {
        return Some(found);
    }
    if let Some(after_in) =
        match_word_ci(chars, pos, "in").and_then(|end| require_space(chars, end))
    {
        if starts_with_ci(chars, after_in, "half an hour") {
            let mut end = after_in + "half an hour".chars().count();
            let tail = consume_from_now(chars, end);
            if let Some(tail_end) = tail {
                end = tail_end;
            }
            return Some((end, 30));
        }
        if let Some((amount, unit_minutes, unit_end)) = en_duration_amount(chars, after_in) {
            let end = consume_from_now(chars, unit_end).unwrap_or(unit_end);
            return Some((end, amount * unit_minutes));
        }
    }
    if let Some((amount, unit_minutes, unit_end)) = en_duration_amount(chars, pos)
        && let Some(tail_end) = consume_from_now(chars, unit_end)
    {
        return Some((tail_end, amount * unit_minutes));
    }
    None
}

fn match_zh_relative_hours(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    if starts_with_ci(chars, pos, "半小时") {
        let end = pos + 3;
        for suffix in ["之后", "以后", "后"] {
            if starts_with_ci(chars, end, suffix) {
                return Some((end + suffix.chars().count(), 30));
            }
        }
        return None;
    }
    let (amount, after_num) = zh_duration_amount(chars, pos)?;
    let (unit, unit_end) =
        if chars.get(after_num) == Some(&'个') && chars.get(after_num + 1) == Some(&'小') {
            (60u32, after_num + 2)
        } else if chars.get(after_num) == Some(&'小') {
            (60, after_num + 1)
        } else if starts_with_ci(chars, after_num, "分钟") {
            (1, after_num + 2)
        } else {
            return None;
        };
    let after_unit = if unit == 60 {
        if chars.get(unit_end) == Some(&'时') {
            unit_end + 1
        } else {
            return None;
        }
    } else {
        unit_end
    };
    let suffix = ["之后", "以后", "后"]
        .into_iter()
        .find(|suffix| starts_with_ci(chars, after_unit, suffix))?;
    Some((after_unit + suffix.chars().count(), amount * unit))
}

fn zh_duration_amount(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    if !digit_boundary_before(chars, pos) {
        return None;
    }
    let (amount, after) = parse_number(chars, pos)?;
    (1..=999).contains(&amount).then_some((amount, after))
}

fn en_duration_amount(chars: &[char], pos: usize) -> Option<(u32, u32, usize)> {
    let (amount, after_num) = parse_en_number(chars, pos)?;
    if !(1..=999).contains(&amount) {
        return None;
    }
    let after_space = require_space(chars, after_num)?;
    for (unit, minutes) in [
        ("hours", 60u32),
        ("hour", 60),
        ("minutes", 1),
        ("minute", 1),
    ] {
        if let Some(end) = match_word_ci(chars, after_space, unit) {
            return Some((amount, minutes, end));
        }
    }
    None
}

fn consume_from_now(chars: &[char], pos: usize) -> Option<usize> {
    let after = require_space(chars, pos)?;
    let end = match_word_ci(chars, after, "from")?;
    let after_from = require_space(chars, end)?;
    match_word_ci(chars, after_from, "now")
}
