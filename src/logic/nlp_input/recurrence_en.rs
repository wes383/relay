//! English recurrence phrase matcher: every day/week/Monday, monthly on the 1st...

use super::date_en::match_weekday_name as match_date_weekday;
use super::numbers::parse_en_number;
use super::recurrence::{daily, monthly, weekly, yearly};
use super::scan::{match_word_ci, require_space, skip_spaces, valid_interval};
use super::types::RecurrenceSpec;

mod day_specs;

use self::day_specs::{
    match_every_year_suffix, match_on_day_spec, parse_day_suffix, parse_yearly_month_day,
};

/// Match an English recurrence phrase; returns the longest candidate.
pub(crate) fn match_at(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let mut best: Option<(usize, RecurrenceSpec)> = None;
    let mut consider = |candidate: Option<(usize, RecurrenceSpec)>| {
        if let Some((end, spec)) = candidate
            && best.as_ref().is_none_or(|(best_end, _)| end > *best_end)
        {
            best = Some((end, spec));
        }
    };
    consider(match_workdays(chars, pos));
    consider(match_every(chars, pos));
    consider(match_every_month_suffix(chars, pos));
    consider(match_standalone(chars, pos));
    consider(match_weekday_range(chars, pos));
    best
}

/// Match a weekday name in recurrence context (all abbreviations allowed).
fn match_weekday(chars: &[char], pos: usize) -> Option<(usize, u8)> {
    match_date_weekday(chars, pos, true)
}

fn match_weekday_list(chars: &[char], pos: usize) -> Option<(usize, Vec<u8>)> {
    let (mut index, first) = match_weekday(chars, pos)?;
    let mut days = vec![first];
    loop {
        let mut probe = skip_spaces(chars, index);
        let mut had_separator = false;
        if matches!(chars.get(probe), Some(',' | '&' | '/')) {
            probe = skip_spaces(chars, probe + 1);
            had_separator = true;
        }
        if let Some(end) = match_word_ci(chars, probe, "and") {
            probe = skip_spaces(chars, end);
            had_separator = true;
        }
        if !had_separator {
            break;
        }
        let Some((after, day)) = match_weekday(chars, probe) else {
            break;
        };
        days.push(day);
        index = after;
    }
    Some((index, days))
}

fn monday_order(day: u8) -> u8 {
    if day == 0 { 6 } else { day - 1 }
}

fn match_weekday_range(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let mut index = pos;
    if let Some(end) = match_word_ci(chars, index, "every") {
        index = require_space(chars, end)?;
    }
    let (after_first, first) = match_weekday(chars, index)?;
    let sep_pos = skip_spaces(chars, after_first);
    let after_sep = if chars.get(sep_pos) == Some(&'-') {
        sep_pos + 1
    } else {
        let end = match_word_ci(chars, sep_pos, "through")
            .or_else(|| match_word_ci(chars, sep_pos, "thru"))
            .or_else(|| match_word_ci(chars, sep_pos, "to"))?;

        require_space(chars, end)?
    };
    let (end, last) = match_weekday(chars, skip_spaces(chars, after_sep))?;
    let (s, e) = (monday_order(first), monday_order(last));
    if s > e {
        return None;
    }
    let days: Vec<u8> = (s..=e).map(|item| (item + 1) % 7).collect();
    weekly(1, days).map(|spec| (end, spec))
}

fn match_workdays(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let p = pos;
    if let Some(end) = match_word_ci(chars, p, "every").and_then(|end| require_space(chars, end))
        && let Some(end) = match_word_ci(chars, end, "workdays")
            .or_else(|| match_word_ci(chars, end, "workday"))
            .or_else(|| match_word_ci(chars, end, "weekdays"))
            .or_else(|| match_word_ci(chars, end, "weekday"))
    {
        return weekly(1, vec![1, 2, 3, 4, 5]).map(|spec| (end, spec));
    }
    if let Some(after_on) = match_word_ci(chars, p, "on").and_then(|end| require_space(chars, end))
        && let Some(end) = match_word_ci(chars, after_on, "weekdays")
            .or_else(|| match_word_ci(chars, after_on, "workdays"))
    {
        return weekly(1, vec![1, 2, 3, 4, 5]).map(|spec| (end, spec));
    }
    let end =
        match_word_ci(chars, p, "weekdays").or_else(|| match_word_ci(chars, p, "workdays"))?;
    weekly(1, vec![1, 2, 3, 4, 5]).map(|spec| (end, spec))
}
fn match_every(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let after_every = match_word_ci(chars, pos, "every")
        .or_else(|| match_word_ci(chars, pos, "each"))
        .and_then(|end| require_space(chars, end))?;
    let mut interval = None;
    let mut index = after_every;
    if let Some(end) =
        match_word_ci(chars, index, "other").and_then(|end| require_space(chars, end))
    {
        interval = Some(2u32);
        index = end;
    } else if let Some((n, end)) = parse_en_number(chars, index)
        && let Some(after) = require_space(chars, end)
    {
        interval = Some(valid_interval(n)?);
        index = after;
    }
    let default_interval = interval.unwrap_or(1);
    // Unit-based phrases.
    for (singular, plural, kind) in [
        ("weekday", "weekdays", 'w'),
        ("workday", "workdays", 'w'),
        ("month", "months", 'm'),
        ("week", "weeks", 'k'),
        ("year", "years", 'y'),
        ("day", "days", 'd'),
    ] {
        for word in [plural, singular] {
            if let Some(end) = match_word_ci(chars, index, word) {
                if kind == 'w' {
                    return weekly(default_interval, vec![1, 2, 3, 4, 5]).map(|spec| (end, spec));
                }
                if kind == 'd' {
                    return daily(default_interval).map(|spec| (end, spec));
                }
                if kind == 'k' {
                    if let Some((list_end, days)) = match_on_weekday_list(chars, end) {
                        return weekly(default_interval, days).map(|spec| (list_end, spec));
                    }
                    return weekly(default_interval, Vec::new()).map(|spec| (end, spec));
                }
                if kind == 'm' {
                    if let Some(day_pos) = match_on_prefix(chars, end)
                        && let Some((day_end, day)) = match_on_day_spec(chars, day_pos)
                    {
                        return monthly(default_interval, Some(day)).map(|spec| (day_end, spec));
                    }
                    return monthly(default_interval, None).map(|spec| (end, spec));
                }
                if let Some(on_pos) = match_on_prefix(chars, end)
                    && let Some((year_end, month, day)) = match_every_year_suffix(chars, on_pos)
                {
                    return yearly(default_interval, Some(month), Some(day))
                        .map(|spec| (year_end, spec));
                }
                return yearly(default_interval, None, None).map(|spec| (end, spec));
            }
        }
    }
    if interval.is_none()
        && let Some((end, month, day)) = parse_yearly_month_day(chars, index)
    {
        return yearly(1, Some(month), Some(day)).map(|spec| (end, spec));
    }
    let (end, days) = match_weekday_list(chars, index)?;
    weekly(default_interval, days).map(|spec| (end, spec))
}

fn match_on_prefix(chars: &[char], pos: usize) -> Option<usize> {
    let spaced = require_space(chars, pos)?;
    match_word_ci(chars, spaced, "on")?;
    Some(spaced)
}

fn match_on_weekday_list(chars: &[char], pos: usize) -> Option<(usize, Vec<u8>)> {
    let spaced = require_space(chars, pos)?;
    let after_on = match_word_ci(chars, spaced, "on").and_then(|end| require_space(chars, end))?;
    match_weekday_list(chars, after_on)
}

fn match_every_month_suffix(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    // `(on )?the 1st of (every|each) month`, `1st of every month`.
    let mut index = pos;
    if let Some(end) = match_word_ci(chars, index, "on") {
        index = require_space(chars, end)?;
    }
    if let Some(end) = match_word_ci(chars, index, "the") {
        index = require_space(chars, end)?;
    }
    let (after_day, day) = parse_day_suffix(chars, index)?;
    let after_space = require_space(chars, after_day)?;
    let after_of =
        match_word_ci(chars, after_space, "of").and_then(|end| require_space(chars, end))?;
    let after_every = match_word_ci(chars, after_of, "every")
        .or_else(|| match_word_ci(chars, after_of, "each"))
        .and_then(|end| require_space(chars, end))?;
    let end = match_word_ci(chars, after_every, "month")?;
    monthly(1, Some(day)).map(|spec| (end, spec))
}

fn match_standalone(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    if let Some(end) = match_word_ci(chars, pos, "daily") {
        return daily(1).map(|spec| (end, spec));
    }
    if let Some(end) = match_word_ci(chars, pos, "weekly") {
        if let Some((list_end, days)) = match_on_weekday_list(chars, end) {
            return weekly(1, days).map(|spec| (list_end, spec));
        }
        return weekly(1, Vec::new()).map(|spec| (end, spec));
    }
    if let Some(end) = match_word_ci(chars, pos, "monthly") {
        if let Some(spaced) = match_on_prefix(chars, end)
            && let Some((day_end, day)) = match_on_day_spec(chars, spaced)
        {
            return monthly(1, Some(day)).map(|spec| (day_end, spec));
        }
        return monthly(1, None).map(|spec| (end, spec));
    }
    if let Some(end) =
        match_word_ci(chars, pos, "yearly").or_else(|| match_word_ci(chars, pos, "annually"))
    {
        if let Some(spaced) = match_on_prefix(chars, end)
            && let Some((year_end, month, day)) = match_every_year_suffix(chars, spaced)
        {
            return yearly(1, Some(month), Some(day)).map(|spec| (year_end, spec));
        }
        return yearly(1, None, None).map(|spec| (end, spec));
    }
    None
}
