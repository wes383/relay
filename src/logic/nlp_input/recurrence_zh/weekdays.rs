//! Chinese weekday characters, units, and weekday-list parsing for recurrence phrases.

use super::super::scan::starts_with_ci;
pub(super) fn weekday_char(ch: char) -> Option<u8> {
    match ch {
        '一' => Some(1),
        '二' => Some(2),
        '三' => Some(3),
        '四' => Some(4),
        '五' => Some(5),
        '六' => Some(6),
        '日' | '天' => Some(0),
        _ => None,
    }
}

pub(super) fn unit_len(chars: &[char], pos: usize) -> Option<usize> {
    if starts_with_ci(chars, pos, "星期") || starts_with_ci(chars, pos, "礼拜") {
        Some(2)
    } else if starts_with_ci(chars, pos, "周") {
        Some(1)
    } else {
        None
    }
}
fn peek_weekday(chars: &[char], pos: usize) -> Option<(usize, u8)> {
    let mut index = pos;
    let has_unit = if starts_with_ci(chars, index, "星期") || starts_with_ci(chars, index, "礼拜")
    {
        index += 2;
        true
    } else if starts_with_ci(chars, index, "周") {
        index += 1;
        true
    } else {
        false
    };
    let day = chars.get(index).and_then(|ch| weekday_char(*ch))?;
    // "每周三点" means every week at 3 o'clock, not every Wednesday.
    if !has_unit && matches!(chars.get(index + 1), Some('点' | '时' | ':' | '：')) {
        return None;
    }
    Some((index + 1, day))
}

fn is_separator(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            ',' | '，' | '、' | '/' | '／' | '和' | '及' | '与' | '或'
        )
}

pub(super) fn parse_weekday_list(chars: &[char], pos: usize) -> Option<(usize, Vec<u8>)> {
    let mut index = pos;
    let mut days = Vec::new();
    let (next, first) = peek_weekday(chars, index)?;
    days.push(first);
    index = next;
    loop {
        let mut probe = index;
        while probe < chars.len() && is_separator(chars[probe]) {
            probe += 1;
        }
        let Some((after, day)) = peek_weekday(chars, probe) else {
            break;
        };
        if after <= index {
            break;
        }
        days.push(day);
        index = after;
    }
    Some((index, days))
}

pub(super) fn consume_once(chars: &[char], pos: usize) -> usize {
    for suffix in ["一次", "1次"] {
        if starts_with_ci(chars, pos, suffix) {
            return pos + suffix.chars().count();
        }
    }
    pos
}
