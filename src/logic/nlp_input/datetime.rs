//! Left-to-right scanner for dates, times, relative hours, and stop dates.

use chrono::NaiveDate;

use super::date_common::add_days;
use super::date_en;
use super::date_zh;
use super::scan::{range_unmasked, require_space, skip_spaces, starts_with_ci};
use super::time;
use super::types::{CharSpan, DateMatch, Env, ParsedSpanKind};

pub(crate) struct DatetimeScan {
    pub date: Option<NaiveDate>,
    pub time: Option<u32>,
    pub stop: Option<(CharSpan, NaiveDate)>,
    pub spans: Vec<(CharSpan, ParsedSpanKind)>,
}

struct Candidate {
    end: usize,
    date: Option<NaiveDate>,
    time: Option<u32>,
    stop: bool,
}

/// Scan all unmasked positions and assign the first date/time/stop values.
pub(crate) fn scan(
    chars: &[char],
    masked: &[bool],
    env: &Env,
    has_recurrence: bool,
) -> DatetimeScan {
    let mut result = DatetimeScan {
        date: None,
        time: None,
        stop: None,
        spans: Vec::new(),
    };
    let mut pos = 0;
    while pos < chars.len() {
        if masked[pos] {
            pos += 1;
            continue;
        }
        let Some(candidate) = match_candidate(chars, pos, env, has_recurrence) else {
            pos += 1;
            continue;
        };
        if candidate.end <= pos || !range_unmasked(masked, pos, candidate.end) {
            pos += 1;
            continue;
        }
        if candidate.stop && has_recurrence {
            if result.stop.is_none()
                && let Some(date) = candidate.date
            {
                result.stop = Some((CharSpan::new(pos, candidate.end), date));
                pos = candidate.end;
                continue;
            }
            pos += 1;
            continue;
        }
        if let Some(date) = candidate.date {
            if result.date.is_none() {
                result.date = Some(date);
                result
                    .spans
                    .push((CharSpan::new(pos, candidate.end), ParsedSpanKind::Date));
                if let Some(minutes) = candidate.time
                    && result.time.is_none()
                {
                    result.time = Some(minutes);
                    result
                        .spans
                        .push((CharSpan::new(pos, candidate.end), ParsedSpanKind::Time));
                }
                pos = candidate.end;
                continue;
            }
            // Date conflict: let the scanner find any time phrase inside later.
            pos += 1;
            continue;
        }
        if let Some(minutes) = candidate.time
            && result.time.is_none()
        {
            result.time = Some(minutes);
            result
                .spans
                .push((CharSpan::new(pos, candidate.end), ParsedSpanKind::Time));
            pos = candidate.end;
            continue;
        }
        pos += 1;
    }
    result
}

fn match_candidate(
    chars: &[char],
    pos: usize,
    env: &Env,
    has_recurrence: bool,
) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    let mut consider = |cand: Option<Candidate>| {
        if let Some(cand) = cand
            && best.as_ref().is_none_or(|current| cand.end > current.end)
        {
            best = Some(cand);
        }
    };
    consider(match_stop_candidate(chars, pos, env, has_recurrence));
    consider(match_date_candidate(chars, pos, env, has_recurrence));
    consider(match_relative_hours_candidate(chars, pos, env));
    consider(match_time_candidate(chars, pos));
    best
}

fn match_time_candidate(chars: &[char], pos: usize) -> Option<Candidate> {
    let found = time::match_at(chars, pos, None)?;
    Some(Candidate {
        end: found.end,
        date: None,
        time: Some(found.minutes),
        stop: false,
    })
}

fn match_relative_hours_candidate(chars: &[char], pos: usize, env: &Env) -> Option<Candidate> {
    let (end, added) = time::match_relative_hours(chars, pos, env)?;
    let total = u64::from(env.now_minutes) + u64::from(added);
    let days = i64::try_from(total / 1440).ok()?;
    let date = add_days(env.today, days)?;
    Some(Candidate {
        end,
        date: Some(date),
        time: Some((total % 1440) as u32),
        stop: false,
    })
}

fn match_date_candidate(
    chars: &[char],
    pos: usize,
    env: &Env,
    has_recurrence: bool,
) -> Option<Candidate> {
    let zh = date_zh::match_at(chars, pos, env);
    let en = date_en::match_at(chars, pos, env);
    let matched: DateMatch = match (zh, en) {
        (Some(a), Some(b)) => {
            if b.end > a.end {
                b
            } else {
                a
            }
        }
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => return None,
    };
    let mut end = matched.end;
    let mut stop = false;
    // Postfix stop markers: "12月31日截止", "Dec 31 through"? (prefix handled separately)
    let suffix_pos = skip_spaces(chars, end);
    for suffix in ["截止", "截至", "为止"] {
        if starts_with_ci(chars, suffix_pos, suffix) {
            end = suffix_pos + suffix.chars().count();
            stop = has_recurrence;
            break;
        }
    }
    // Adjacent time with the date's implied day period.
    let tpos = skip_adjacent_time_start(chars, end);
    let mut time_value = matched.time_hint;
    if tpos < chars.len()
        && let Some(found) = time::match_at(chars, tpos, matched.period)
    {
        end = end.max(found.end);
        time_value = Some(found.minutes);
    }
    Some(Candidate {
        end,
        date: Some(matched.date),
        time: time_value,
        stop,
    })
}

fn skip_adjacent_time_start(chars: &[char], end: usize) -> usize {
    let after_spaces = skip_spaces(chars, end);
    if matches!(chars.get(after_spaces), Some(',' | '，')) {
        skip_spaces(chars, after_spaces + 1)
    } else {
        after_spaces
    }
}

fn match_stop_candidate(
    chars: &[char],
    pos: usize,
    env: &Env,
    has_recurrence: bool,
) -> Option<Candidate> {
    // Chinese stop prefixes: 直到/截止到/截止/截至/到 (+ optional 为止/前 suffix).
    for prefix in ["直到", "截止到", "截止", "截至", "到"] {
        if starts_with_ci(chars, pos, prefix) {
            let after = skip_spaces(chars, pos + prefix.chars().count());
            return zh_stop_tail(chars, pos, after, env, has_recurrence);
        }
    }
    // English stop prefixes: until/till/ending/through/thru.
    for word in ["until", "till", "ending", "through", "thru"] {
        if let Some(end) = super::scan::match_word_ci(chars, pos, word)
            && let Some(after) = require_space(chars, end)
            && let Some(matched) = date_en::match_at(chars, after, env)
        {
            return Some(finish_stop(pos, matched.end, matched.date, has_recurrence));
        }
    }
    None
}

fn zh_stop_tail(
    chars: &[char],
    pos: usize,
    core_pos: usize,
    env: &Env,
    has_recurrence: bool,
) -> Option<Candidate> {
    let mut matched = date_zh::match_core(chars, core_pos, env)?;
    // The core starts after the stop prefix; let the stop matcher own suffixes.
    if matched.end <= core_pos {
        return None;
    }
    let suffix_pos = skip_spaces(chars, matched.end);
    for suffix in ["为止", "之前", "以前", "前"] {
        if starts_with_ci(chars, suffix_pos, suffix) {
            matched.end = suffix_pos + suffix.chars().count();
            break;
        }
    }
    Some(finish_stop(pos, matched.end, matched.date, has_recurrence))
}

fn finish_stop(_start: usize, end: usize, date: NaiveDate, has_recurrence: bool) -> Candidate {
    Candidate {
        end,
        date: Some(date),
        time: None,
        stop: has_recurrence,
    }
}
