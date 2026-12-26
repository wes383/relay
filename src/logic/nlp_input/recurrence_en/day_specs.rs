//! Day-of-month and yearly month/day suffixes for English recurrence phrases.

use super::super::date_common::days_in_month;
use super::super::date_en_abs::{MonthDayMatch, parse_day_month, parse_month_day};
use super::super::numbers::{parse_ascii_u32, parse_ordinal};
use super::super::scan::{boundary_after, match_word_ci, require_space};
pub(super) fn parse_day_suffix(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    let (day, after) = parse_ordinal(chars, pos)?;
    (1..=31).contains(&day).then_some((after, day))
}

pub(super) fn match_on_day_spec(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    let end = match_word_ci(chars, pos, "on")?;
    let after_on = require_space(chars, end)?;
    let after_the = match_word_ci(chars, after_on, "the")
        .and_then(|end| require_space(chars, end))
        .unwrap_or(after_on);
    if let Some((end, _)) = match_month_word_phrase(chars, after_the, &["last", "day"]) {
        return Some((end, 31));
    }
    if let Some(end) = match_word_ci(chars, after_the, "day") {
        let after_day = require_space(chars, end)?;
        let (day, end) = parse_ascii_u32(chars, after_day, 2)?;
        return ((1..=31).contains(&day) && boundary_after(chars, end)).then_some((end, day));
    }
    parse_day_suffix(chars, after_the)
}

fn match_month_word_phrase(chars: &[char], pos: usize, words: &[&str]) -> Option<(usize, ())> {
    let mut index = pos;
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            index = require_space(chars, index)?;
        }
        index = match_word_ci(chars, index, word)?;
    }
    Some((index, ()))
}

pub(super) fn parse_yearly_month_day(chars: &[char], pos: usize) -> Option<(usize, u32, u32)> {
    for parse in [parse_month_day, parse_day_month] {
        if let Some(MonthDayMatch {
            end, month, day, ..
        }) = parse(chars, pos)
            && (1..=12).contains(&month)
            && (1..=days_in_month(2024, month)).contains(&day)
        {
            return Some((end, month, day));
        }
    }
    None
}

pub(super) fn match_every_year_suffix(chars: &[char], pos: usize) -> Option<(usize, u32, u32)> {
    let end = match_word_ci(chars, pos, "on")?;
    let after = require_space(chars, end)?;
    parse_yearly_month_day(chars, after)
}
