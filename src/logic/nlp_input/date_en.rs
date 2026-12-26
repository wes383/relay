//! English relative/calendar date expressions.

use super::date_common::{
    add_days, next_weekday_on_or_after, weekday_in_current_week, weekday_in_next_week, weekend_date,
};
use super::date_en_abs::match_abs;
use super::scan::{
    boundary_before, match_any_word_ci, match_word_ci, require_space, skip_spaces, starts_with_ci,
};
use super::types::{DateMatch, DayPeriod, Env};

mod relative;

use self::relative::{match_end_of_month, match_next_units, match_relative_duration};
const PREPOSITIONS: &[&str] = &[
    "starting on",
    "beginning on",
    "due by",
    "due on",
    "starting",
    "beginning",
    "before",
    "from",
    "on",
    "by",
    "due",
];

/// Match an English date expression with optional preposition.
pub(crate) fn match_at(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    if let Some((prefix_end, _)) = match_preposition(chars, pos)
        && let Some(mut matched) = match_core(chars, prefix_end, env)
    {
        matched.end = matched.end.max(prefix_end);
        return Some(matched);
    }
    match_core(chars, pos, env)
}

fn match_preposition(chars: &[char], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(chars, pos) {
        return None;
    }
    for phrase in PREPOSITIONS {
        if !starts_with_ci(chars, pos, phrase) {
            continue;
        }
        let end = pos + phrase.chars().count();
        if !super::scan::boundary_after(chars, end) {
            continue;
        }
        if let Some(after) = require_space(chars, end) {
            return Some((after, phrase));
        }
    }
    None
}

fn match_core(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    if let Some(found) = match_abs(chars, pos, env) {
        return Some(DateMatch {
            end: found.0,
            date: found.1,
            period: None,
            time_hint: None,
        });
    }
    if let Some(found) = match_day_word(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_weekend(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_this_day_part(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_weekday(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_next_units(chars, pos, env) {
        return Some(found);
    }
    if let Some(found) = match_end_of_month(chars, pos, env) {
        return Some(found);
    }
    match_relative_duration(chars, pos, env)
}

fn match_day_word(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let end = match_any_word_ci(chars, pos, &["today", "tonight", "tomorrow"])?.1;
    let word_end = end;
    let lower: String = chars[pos..end]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    let (offset, period) = match lower.as_str() {
        "tonight" => (0i64, Some(DayPeriod::Evening)),
        "tomorrow" => (1, None),
        _ => (0, None),
    };
    let date = add_days(env.today, offset)?;
    let (end, period, time_hint) = match_day_part_suffix(chars, word_end, period);
    Some(DateMatch {
        end,
        date,
        period,
        time_hint,
    })
}

fn match_day_part_suffix(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
) -> (usize, Option<DayPeriod>, Option<u32>) {
    let after_space = skip_spaces(chars, pos);
    if after_space == pos {
        return (pos, default_period, None);
    }
    let words: &[(&str, DayPeriod, Option<u32>)] = &[
        ("afternoon", DayPeriod::Afternoon, None),
        ("midnight", DayPeriod::Morning, Some(0)),
        ("morning", DayPeriod::Morning, None),
        ("evening", DayPeriod::Evening, None),
        ("midday", DayPeriod::Noon, Some(12 * 60)),
        ("night", DayPeriod::Evening, None),
        ("noon", DayPeriod::Noon, Some(12 * 60)),
    ];
    for (word, period, hint) in words {
        if let Some(end) = match_word_ci(chars, after_space, word) {
            return (end, Some(*period), *hint);
        }
    }
    (pos, default_period, None)
}

fn match_this_day_part(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    let after_this = match_word_ci(chars, pos, "this")?;
    require_space(chars, after_this)?;
    let (end, period, hint) = match_day_part_suffix(chars, after_this, None);
    if end == after_this || period.is_none() {
        return None;
    }
    Some(DateMatch {
        end,
        date: env.today,
        period,
        time_hint: hint,
    })
}

fn match_weekend(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    if let Some(end) = match_word_ci(chars, pos, "next") {
        let after = require_space(chars, end)?;
        if let Some(end) = match_word_ci(chars, after, "weekend") {
            let date = add_days(weekend_date(env.today, env.week_start), 7)?;
            return Some(DateMatch {
                end,
                date,
                period: None,
                time_hint: None,
            });
        }
    }
    let base_end = match_word_ci(chars, pos, "this")
        .and_then(|end| require_space(chars, end))
        .and_then(|after| match_word_ci(chars, after, "weekend"));
    if let Some(end) = base_end {
        return Some(DateMatch {
            end,
            date: weekend_date(env.today, env.week_start),
            period: None,
            time_hint: None,
        });
    }
    let end = match_word_ci(chars, pos, "weekend")?;
    Some(DateMatch {
        end,
        date: weekend_date(env.today, env.week_start),
        period: None,
        time_hint: None,
    })
}

const WEEKDAYS: &[(&str, u8)] = &[
    ("wednesday", 3),
    ("thursday", 4),
    ("saturday", 6),
    ("tuesday", 2),
    ("sunday", 0),
    ("monday", 1),
    ("friday", 5),
];

const SHORT_WEEKDAYS: &[(&str, u8, bool)] = &[
    ("thurs", 4, false),
    ("tues", 2, false),
    ("thur", 4, false),
    ("mon", 1, false),
    ("tue", 2, false),
    ("thu", 4, false),
    ("wed", 3, true),
    ("fri", 5, false),
    ("sat", 6, true),
    ("sun", 0, true),
];

/// Match a full/short weekday name. Returns `(end, sunday-zero weekday)`.
pub(crate) fn match_weekday_name(
    chars: &[char],
    pos: usize,
    allow_ambiguous_short: bool,
) -> Option<(usize, u8)> {
    if !boundary_before(chars, pos) {
        return None;
    }
    for (name, weekday) in WEEKDAYS {
        if let Some(end) = match_word_ci(chars, pos, name) {
            return Some((end, *weekday));
        }
    }
    let upper = chars.get(pos).is_some_and(|ch| ch.is_uppercase());
    for (name, weekday, ambiguous) in SHORT_WEEKDAYS {
        if *ambiguous && !(allow_ambiguous_short || upper) {
            continue;
        }
        if let Some(end) = match_word_ci(chars, pos, name) {
            return Some((end, *weekday));
        }
    }
    None
}

fn match_weekday(chars: &[char], pos: usize, env: &Env) -> Option<DateMatch> {
    for (qualifier, delta_weeks) in [("next", 1i64), ("this", 0i64)] {
        if let Some(end) = match_word_ci(chars, pos, qualifier)
            && let Some(after) = require_space(chars, end)
            && let Some((end, weekday)) = match_weekday_name(chars, after, true)
        {
            let date = if delta_weeks == 1 {
                weekday_in_next_week(env.today, env.week_start, weekday)
            } else {
                weekday_in_current_week(env.today, env.week_start, weekday)
            };
            return Some(DateMatch {
                end,
                date,
                period: None,
                time_hint: None,
            });
        }
    }
    // Ambiguous short forms (sat/sun/wed) need capitalization unless a
    // next/this qualifier or "every" precedes them.
    let (end, weekday) = match_weekday_name(chars, pos, false)?;
    Some(DateMatch {
        end,
        date: next_weekday_on_or_after(env.today, weekday),
        period: None,
        time_hint: None,
    })
}
