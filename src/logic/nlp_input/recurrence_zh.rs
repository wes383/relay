//! Chinese recurrence phrase matcher: 每天/每周一三五/每月1号/每年12月31日...

use super::date_common::days_in_month;
use super::numbers::parse_number;
use super::recurrence::{daily, monthly, weekly, yearly};
use super::scan::{skip_spaces, starts_with_ci, valid_interval};
use super::types::RecurrenceSpec;

mod weekdays;

use self::weekdays::{consume_once, parse_weekday_list, unit_len, weekday_char};

/// Match a Chinese recurrence phrase; returns the longest candidate.
pub(crate) fn match_at(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let mut best: Option<(usize, RecurrenceSpec)> = None;
    let mut consider = |candidate: Option<(usize, RecurrenceSpec)>| {
        if let Some((end, spec)) = candidate
            && best.as_ref().is_none_or(|(best_end, _)| end > *best_end)
        {
            best = Some((end, spec));
        }
    };
    consider(match_weekday_range(chars, pos));
    consider(match_workdays(chars, pos));
    consider(match_daily(chars, pos));
    consider(match_weekly(chars, pos));
    consider(match_monthly(chars, pos));
    consider(match_yearly(chars, pos));
    best
}
fn match_weekday_range(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let mut index = pos;
    if chars.get(index) == Some(&'每') {
        index += 1;
    }
    let unit = unit_len(chars, index)?;
    index += unit;
    let first = chars.get(index).and_then(|ch| weekday_char(*ch))?;
    index += 1;
    if !matches!(chars.get(index), Some('到' | '至')) {
        return None;
    }
    index += 1;
    if let Some(more) = unit_len(chars, index) {
        index += more;
    }
    let last = chars.get(index).and_then(|ch| weekday_char(*ch))?;
    let end = index + 1;
    // Iterate in Monday..Sunday order.
    let start_idx = if first == 0 { 6 } else { first - 1 };
    let end_idx = if last == 0 { 6 } else { last - 1 };
    if start_idx > end_idx {
        return None;
    }
    let days: Vec<u8> = (start_idx..=end_idx).map(|i| (i + 1) % 7).collect();
    weekly(1, days).map(|spec| (end, spec))
}

fn match_workdays(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let end = if starts_with_ci(chars, pos, "每个工作日") {
        pos + 5
    } else if starts_with_ci(chars, pos, "每工作日") {
        pos + 4
    } else if starts_with_ci(chars, pos, "工作日") {
        let end = pos + 3;
        let allowed = match chars.get(end) {
            None => true,
            Some(ch)
                if ch.is_whitespace()
                    || !super::scan::is_cjk(*ch) && !ch.is_ascii_alphanumeric() =>
            {
                true
            }
            Some(ch) if ch.is_ascii_digit() => true,
            Some(_) => [
                "早上", "早晨", "上午", "中午", "下午", "傍晚", "晚上", "凌晨", "夜里", "夜间",
                "前", "之前", "以前",
            ]
            .iter()
            .any(|word| starts_with_ci(chars, end, word)),
        };
        if !allowed {
            return None;
        }
        end
    } else {
        return None;
    };
    weekly(1, vec![1, 2, 3, 4, 5]).map(|spec| (end, spec))
}

fn match_daily(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    for word in ["每天", "每日", "天天"] {
        if starts_with_ci(chars, pos, word) {
            return daily(1).map(|spec| (pos + word.chars().count(), spec));
        }
    }
    if let Some(after) = starts_with_ci(chars, pos, "每隔").then_some(pos + 2) {
        let (n, after_n) = parse_number(chars, after)?;
        if !starts_with_ci(chars, after_n, "天") {
            return None;
        }
        let interval = if n == 1 { 2 } else { n };
        return daily(valid_interval(interval)?).map(|spec| (after_n + 1, spec));
    }
    if starts_with_ci(chars, pos, "每") {
        let after = pos + 1;
        if let Some((n, after_n)) = parse_number(chars, after)
            && starts_with_ci(chars, after_n, "天")
        {
            return daily(valid_interval(n)?).map(|spec| (after_n + 1, spec));
        }
    }
    if starts_with_ci(chars, pos, "隔") {
        let after = pos + 1;
        if let Some((n, after_n)) = parse_number(chars, after)
            && starts_with_ci(chars, after_n, "天")
        {
            return daily(valid_interval(n + 1)?).map(|spec| (after_n + 1, spec));
        }
        if starts_with_ci(chars, after, "天") {
            return daily(2).map(|spec| (after + 1, spec));
        }
    }
    None
}
fn parse_interval_prefix(chars: &[char], pos: usize, units: &[&str]) -> Option<(u32, usize)> {
    let (interval, after_n) =
        if let Some(after) = starts_with_ci(chars, pos, "每隔").then_some(pos + 2) {
            let (n, after_number) = parse_number(chars, after)?;
            (if n == 1 { 2 } else { n }, after_number)
        } else if starts_with_ci(chars, pos, "每") {
            let after = pos + 1;
            let (n, after_number) = parse_number(chars, after)?;
            (n, after_number)
        } else if starts_with_ci(chars, pos, "隔") {
            let after = pos + 1;
            let (n, after_number) = parse_number(chars, after)?;
            (n + 1, after_number)
        } else {
            return None;
        };
    let interval = valid_interval(interval)?;
    let mut index = after_n;
    if chars.get(index) == Some(&'个') {
        let after_ge = index + 1;
        if units
            .iter()
            .any(|unit| starts_with_ci(chars, after_ge, unit))
        {
            index = after_ge;
        }
    }
    for unit in units {
        if starts_with_ci(chars, index, unit) {
            return Some((interval, index + unit.chars().count()));
        }
    }
    None
}

fn match_weekly(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    // 每周末 -> every Saturday and Sunday.
    if starts_with_ci(chars, pos, "每个周末") || starts_with_ci(chars, pos, "每周末") {
        let len = if starts_with_ci(chars, pos, "每个周末") {
            4
        } else {
            3
        };
        return weekly(1, vec![0, 6]).map(|spec| (pos + len, spec));
    }
    // Bare prefix: 每周/每星期/每礼拜 with optional weekday list.
    if starts_with_ci(chars, pos, "每") {
        let after_every = pos + 1;
        for unit in ["星期", "礼拜", "周"] {
            if starts_with_ci(chars, after_every, unit) && unit_len(chars, after_every).is_some() {
                let after_unit = after_every + unit.chars().count();
                if let Some((list_end, days)) = parse_weekday_list(chars, after_unit) {
                    let end = consume_once(chars, list_end);
                    return weekly(1, days).map(|spec| (end, spec));
                }
                let end = consume_once(chars, after_unit);
                return weekly(1, Vec::new()).map(|spec| (end, spec));
            }
        }
    }
    if starts_with_ci(chars, pos, "隔周") {
        let end = consume_once(chars, pos + 2);
        return weekly(2, Vec::new()).map(|spec| (end, spec));
    }
    if starts_with_ci(chars, pos, "每隔周") {
        let end = consume_once(chars, pos + 3);
        return weekly(2, Vec::new()).map(|spec| (end, spec));
    }
    let (interval, after_unit) = parse_interval_prefix(chars, pos, &["星期", "礼拜", "周"])?;
    // Optional "on weekday" list after 每N周 (e.g. 每两周的周一).
    let list_pos = after_unit;
    if let Some((list_end, days)) = parse_weekday_list(chars, list_pos) {
        let end = consume_once(chars, list_end);
        return weekly(interval, days).map(|spec| (end, spec));
    }
    let end = consume_once(chars, after_unit);
    weekly(interval, Vec::new()).map(|spec| (end, spec))
}

fn match_monthly(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let (interval, after_unit) = if starts_with_ci(chars, pos, "每个月") {
        (1, pos + 3)
    } else if starts_with_ci(chars, pos, "每月") {
        (1, pos + 2)
    } else {
        parse_interval_prefix(chars, pos, &["月"])?
    };
    let mut index = after_unit;
    if chars.get(index) == Some(&'的') {
        index += 1;
    }
    let mut day = None;
    if starts_with_ci(chars, index, "月底") {
        day = Some(31);
        index += 2;
    } else if starts_with_ci(chars, index, "最后一天") {
        day = Some(31);
        index += 4;
    } else if chars.get(index) == Some(&'底') {
        day = Some(31);
        index += 1;
    } else {
        let mut probe = index;
        if chars.get(probe) == Some(&'第') {
            probe += 1;
        }
        if let Some((candidate, after_n)) = parse_number(chars, probe) {
            if matches!(chars.get(after_n), Some('号' | '日' | '天')) {
                if !(1..=31).contains(&candidate) {
                    return None;
                }
                day = Some(candidate);
                index = after_n + 1;
            } else if starts_with_ci(chars, after_n, "次") {
                // "每月5次" is a frequency, not a day-of-month rule.
                return None;
            }
        }
    }
    let end = consume_once(chars, index);
    monthly(interval, day).map(|spec| (end, spec))
}

fn match_yearly(chars: &[char], pos: usize) -> Option<(usize, RecurrenceSpec)> {
    let (interval, after_year) = if starts_with_ci(chars, pos, "每年") {
        (1, pos + 2)
    } else if starts_with_ci(chars, pos, "每一年") {
        (1, pos + 3)
    } else {
        parse_interval_prefix(chars, pos, &["年"])?
    };
    if starts_with_ci(chars, after_year, "级") {
        return None;
    }
    let spec_pos = skip_spaces(chars, after_year);
    if let Some((month, after_month)) = parse_number(chars, spec_pos)
        && chars.get(after_month) == Some(&'月')
    {
        if !(1..=12).contains(&month) {
            return None;
        }
        let (day, after_day) = parse_number(chars, after_month + 1)?;
        let max_day = days_in_month(2024, month);
        if day == 0 || day > max_day {
            return None;
        }
        let mut end = after_day;
        if matches!(chars.get(end), Some('日' | '号')) {
            end += 1;
        }
        let end = consume_once(chars, end);
        return yearly(interval, Some(month), Some(day)).map(|spec| (end, spec));
    }
    let end = consume_once(chars, spec_pos);
    yearly(interval, None, None).map(|spec| (end, spec))
}
