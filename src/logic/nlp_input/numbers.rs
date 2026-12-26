//! Number word parsing shared by Chinese and English matchers.

use super::scan::{boundary_after, boundary_before};

/// Parse a run of ASCII digits (up to `max_digits`); rejects longer runs.
pub(crate) fn parse_ascii_u32(
    chars: &[char],
    pos: usize,
    max_digits: usize,
) -> Option<(u32, usize)> {
    let mut end = pos;
    while end < chars.len() && chars[end].is_ascii_digit() {
        end += 1;
    }
    let count = end - pos;
    if count == 0 || count > max_digits {
        return None;
    }
    let value: u32 = chars[pos..end].iter().collect::<String>().parse().ok()?;
    Some((value, end))
}

/// Parse a Chinese numeral from 0 to 99 (digits, 十, 十一, 二十, 三十五...).
pub(crate) fn parse_cn_number(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    let first = *chars.get(pos)?;
    if let Some(digit) = cn_digit(first) {
        if digit == 0 {
            return None;
        }
        if chars.get(pos + 1) == Some(&'十') {
            let mut end = pos + 2;
            let mut value = digit * 10;
            if let Some(next) = chars.get(end).and_then(|ch| cn_digit(*ch))
                && next > 0
            {
                value += next;
                end += 1;
            }
            return Some((value, end));
        }
        return Some((digit, pos + 1));
    }
    if first == '十' {
        let mut value = 10;
        let mut end = pos + 1;
        if let Some(next) = chars.get(end).and_then(|ch| cn_digit(*ch))
            && next > 0
        {
            value += next;
            end += 1;
        }
        return Some((value, end));
    }
    None
}

/// Parse ASCII digits or a Chinese numeral.
pub(crate) fn parse_number(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    if let Some(result) = parse_ascii_u32(chars, pos, 4) {
        return Some(result);
    }
    parse_cn_number(chars, pos)
}

/// Parse a Chinese digit character (0..=9).
pub(crate) fn cn_digit(ch: char) -> Option<u32> {
    match ch {
        '零' => Some(0),
        '一' => Some(1),
        '二' | '两' => Some(2),
        '三' => Some(3),
        '四' => Some(4),
        '五' => Some(5),
        '六' => Some(6),
        '七' => Some(7),
        '八' => Some(8),
        '九' => Some(9),
        _ => None,
    }
}

const EN_WORDS: &[(&str, u32)] = &[
    ("fifteen", 15),
    ("fourteen", 14),
    ("thirteen", 13),
    ("eleven", 11),
    ("twelve", 12),
    ("twenty", 20),
    ("thirty", 30),
    ("three", 3),
    ("seven", 7),
    ("eight", 8),
    ("four", 4),
    ("five", 5),
    ("nine", 9),
    ("one", 1),
    ("two", 2),
    ("six", 6),
    ("ten", 10),
    ("an", 1),
    ("a", 1),
];

/// Parse ASCII digits or an English number word (a/an/one..twelve, twenty, thirty).
pub(crate) fn parse_en_number(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    if let Some(result) = parse_ascii_u32(chars, pos, 3) {
        return Some(result);
    }
    if !boundary_before(chars, pos) {
        return None;
    }
    for (word, value) in EN_WORDS {
        if let Some(end) = match_any_word_ci_len(chars, pos, word) {
            return Some((*value, end));
        }
    }
    None
}

fn match_any_word_ci_len(chars: &[char], pos: usize, word: &str) -> Option<usize> {
    let end = pos + word.chars().count();
    super::scan::starts_with_ci(chars, pos, word)
        .then_some(end)
        .filter(|end| boundary_after(chars, *end))
}

/// Parse "1st/2nd/3rd/4th/21st..." style English ordinals.
pub(crate) fn parse_ordinal(chars: &[char], pos: usize) -> Option<(u32, usize)> {
    let (value, num_end) = parse_ascii_u32(chars, pos, 2)?;
    let rest: String = chars
        .iter()
        .skip(num_end)
        .take(2)
        .flat_map(|ch| ch.to_lowercase())
        .collect();
    let suffix_len = if rest.starts_with("th")
        || rest.starts_with("st")
        || rest.starts_with("nd")
        || rest.starts_with("rd")
    {
        2
    } else {
        0
    };
    let end = num_end + suffix_len;
    boundary_after(chars, end).then_some((value, end))
}
