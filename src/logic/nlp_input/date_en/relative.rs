//! English relative durations and next-period phrases (`in 3 days`, `next month`, `end of month`).

use chrono::{Datelike, NaiveDate};

use super::super::date_common::{
    add_days, add_months_clamped, end_of_month, first_of_month_after, next_week_start,
};
use super::super::numbers::parse_en_number;
use super::super::scan::{boundary_after, match_word_ci, require_space, starts_with_ci};
use super::super::types::{DateMatch, Env};
pub(super) fn match_next_units(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let after_next = require_space(chars, match_word_ci(chars, pos, "next")?)?;
    if let Some(end) = match_word_ci(chars, after_next, "week") {
        return Some(DateMatch {
            end,
            date: next_week_start(env.today, env.week_start),
            period: None,
            time_hint: None,
        });
    }
    if let Some(end) = match_word_ci(chars, after_next, "month") {
        return Some(DateMatch {
            end,
            date: first_of_month_after(env.today, 1),
            period: None,
            time_hint: None,
        });
    }
    if let Some(end) = match_word_ci(chars, after_next, "year") {
        let date = NaiveDate::from_ymd_opt(env.today.year() + 1, 1, 1)?;
        return Some(DateMatch {
            end,
            date,
            period: None,
            time_hint: None,
        });
    }
    None
}

pub(super) fn match_end_of_month(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let end = match_word_ci(chars, pos, "end")?;
    let after = require_space(chars, end)?;
    let after_of = require_space(chars, match_word_ci(chars, after, "of")?)?;
    let after_the = match_word_ci(chars, after_of, "the")
        .and_then(|end| require_space(chars, end))
        .unwrap_or(after_of);
    let end = match_word_ci(chars, after_the, "month")?;
    let date = end_of_month(env.today.year(), env.today.month());
    Some(DateMatch {
        end,
        date,
        period: None,
        time_hint: None,
    })
}

fn match_unit(chars: &[char], pos: usize) -> Option<(usize, i64, bool)> {
    // Returns (end, unit kind multiplier as days/months, is_months).
    let options: &[(&str, i64, bool)] = &[
        ("months", 1, true),
        ("month", 1, true),
        ("weeks", 7, false),
        ("week", 7, false),
        ("years", 12, true),
        ("year", 12, true),
        ("days", 1, false),
        ("day", 1, false),
    ];
    for (word, amount, is_months) in options {
        if let Some(end) = match_word_ci(chars, pos, word) {
            return Some((end, *amount, *is_months));
        }
    }
    None
}

fn apply_duration(env: &Env, amount: u32, unit_amount: i64, is_months: bool) -> Option<NaiveDate> {
    let n = i64::from(amount);
    if is_months {
        Some(add_months_clamped(env.today, n * unit_amount))
    } else {
        add_days(env.today, n * unit_amount)
    }
}

fn parse_duration_body(chars: &[char], num_pos: usize) -> Option<(usize, u32, i64, bool)> {
    let (amount, after_num) = parse_en_number(chars, num_pos)?;
    if amount == 0 || amount > 999 {
        return None;
    }
    let after_space = require_space(chars, after_num)?;
    let (unit_end, unit_amount, is_months) = match_unit(chars, after_space)?;
    Some((unit_end, amount, unit_amount, is_months))
}

pub(super) fn match_relative_duration(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    // `in N days/weeks/months/years` with optional `from now|from today|later`.
    if let Some(after_in) =
        match_word_ci(chars, pos, "in").and_then(|end| require_space(chars, end))
        && let Some((unit_end, amount, unit_amount, is_months)) =
            parse_duration_body(chars, after_in)
    {
        let end = consume_duration_tail(chars, unit_end).unwrap_or(unit_end);
        let date = apply_duration(env, amount, unit_amount, is_months)?;
        return Some(DateMatch {
            end,
            date,
            period: None,
            time_hint: None,
        });
    }
    // `N days from now|from today|later`.
    if let Some((unit_end, amount, unit_amount, is_months)) = parse_duration_body(chars, pos)
        && let Some(tail_end) = consume_duration_tail(chars, unit_end)
    {
        let date = apply_duration(env, amount, unit_amount, is_months)?;
        return Some(DateMatch {
            end: tail_end,
            date,
            period: None,
            time_hint: None,
        });
    }
    None
}

fn consume_duration_tail(chars: &[char], pos: usize) -> Option<usize> {
    let after = require_space(chars, pos)?;
    for phrase in ["from now", "from today", "later"] {
        if starts_with_ci(chars, after, phrase) {
            let end = after + phrase.chars().count();
            if boundary_after(chars, end) {
                return Some(end);
            }
        }
    }
    None
}
