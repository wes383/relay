//! Clock-time and relative-duration matchers (Chinese and English).

use super::scan::{
    boundary_before, match_any_word_ci, match_word_ci, require_space, skip_spaces, starts_with_ci,
};
use super::types::{DayPeriod, TimeMatch};

mod en;
mod relative;
mod zh;

use self::en::match_en_clock_full;
pub(crate) use self::relative::match_relative_hours;
use self::zh::match_zh_clock_full;
/// Match a standalone clock time expression at `pos`.
pub(crate) fn match_at(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
) -> Option<TimeMatch> {
    let mut start = pos;
    let mut prefixed = false;
    if matches!(chars.get(pos), Some('在' | '于')) {
        start = skip_spaces(chars, pos + 1);
        prefixed = true;
    } else if let Some((after, _)) = match_en_time_prefix(chars, pos) {
        start = after;
        prefixed = true;
    }
    if let Some(found) = match_body(chars, start, default_period, prefixed) {
        return Some(found);
    }
    if prefixed {
        return match_body(chars, pos, default_period, false);
    }
    None
}

fn match_en_time_prefix(chars: &[char], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(chars, pos) {
        return None;
    }
    for word in ["before", "at", "by"] {
        if let Some(end) = match_word_ci(chars, pos, word)
            && let Some(after) = require_space(chars, end)
        {
            return Some((after, word));
        }
    }
    None
}

fn match_body(
    chars: &[char],
    pos: usize,
    default_period: Option<DayPeriod>,
    at_prefixed: bool,
) -> Option<TimeMatch> {
    if let Some(found) = match_en_clock_full(chars, pos, default_period, at_prefixed) {
        return Some(found);
    }
    if let Some(found) = match_zh_clock_full(chars, pos, default_period) {
        return Some(found);
    }
    match_named_time(chars, pos)
}

fn match_named_time(chars: &[char], pos: usize) -> Option<TimeMatch> {
    let zh_options: &[(&str, u32)] = &[
        ("中午", 12 * 60),
        ("正午", 12 * 60),
        ("午夜", 0),
        ("半夜", 0),
    ];
    for (word, minutes) in zh_options {
        if starts_with_ci(chars, pos, word) {
            let mut end = pos + word.chars().count();
            for suffix in ["之前", "以前", "前"] {
                if starts_with_ci(chars, end, suffix) {
                    end += suffix.chars().count();
                    break;
                }
            }
            return Some(TimeMatch {
                end,
                minutes: *minutes,
            });
        }
    }
    let (index, end) = match_any_word_ci(chars, pos, &["midnight", "midday", "noon"])?;
    let minutes = match index {
        0 => 0,
        _ => 12 * 60,
    };
    Some(TimeMatch { end, minutes })
}

fn resolve_ampm(hour: u32, minutes: u32, pm: bool) -> Option<u32> {
    if !(1..=12).contains(&hour) {
        return None;
    }
    let hour = match (hour, pm) {
        (12, false) => 0,
        (12, true) => 12,
        (h, true) => h + 12,
        (h, false) => h,
    };
    Some(hour * 60 + minutes)
}

fn apply_period(hour: u32, minutes: u32, period: DayPeriod) -> Option<u32> {
    if hour > 23 {
        return None;
    }
    let hour = match period {
        DayPeriod::Morning => {
            if hour == 12 {
                0
            } else {
                hour
            }
        }
        DayPeriod::Noon => {
            if (1..=6).contains(&hour) {
                hour + 12
            } else {
                hour
            }
        }
        DayPeriod::Afternoon => {
            if (1..=11).contains(&hour) {
                hour + 12
            } else {
                hour
            }
        }
        DayPeriod::Evening => match hour {
            12 => 0,
            1..=11 => hour + 12,
            _ => hour,
        },
    };
    Some(hour * 60 + minutes)
}

fn zh_bare_hour(hour: u32, minutes: u32) -> Option<u32> {
    if hour > 23 {
        return None;
    }
    let hour = if (1..=6).contains(&hour) {
        hour + 12
    } else {
        hour
    };
    Some(hour * 60 + minutes)
}
