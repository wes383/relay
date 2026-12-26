//! Stop-condition count phrases: `共5次`, `for 3 times`, `2 times total`.

use super::numbers::{parse_en_number, parse_number};
use super::scan::{
    boundary_before, match_any_word_ci, match_word_ci, require_space, skip_spaces, starts_with_ci,
    valid_occurrences,
};

/// Match a count phrase at `pos`, returning `(end, count)`.
pub(crate) fn match_count_at(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    match_zh_count(chars, pos).or_else(|| match_en_count(chars, pos))
}

fn match_zh_count(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    let prefixes = ["总共", "一共", "总计", "累计", "重复", "最多", "共", "限"];
    let mut index = None;
    for prefix in prefixes {
        if starts_with_ci(chars, pos, prefix) {
            index = Some(pos + prefix.chars().count());
            break;
        }
    }
    let after_prefix = skip_spaces(chars, index?);
    let (count, after_n) = parse_number(chars, after_prefix)?;
    let count = valid_occurrences(count)?;
    if !starts_with_ci(chars, after_n, "次") {
        return None;
    }
    Some((after_n + 1, count))
}

fn match_en_count(chars: &[char], pos: usize) -> Option<(usize, u32)> {
    if !boundary_before(chars, pos) {
        return None;
    }
    // `for N times|occurrences`
    if let Some(end) = match_word_ci(chars, pos, "for").and_then(|end| require_space(chars, end))
        && let Some((count, after_n)) = parse_en_number(chars, end)
        && let Some(count) = valid_occurrences(count)
        && let Some(after_space) = require_space(chars, after_n)
        && let Some((idx, unit_end)) =
            match_any_word_ci(chars, after_space, &["occurrences", "times"])
    {
        let _ = idx;
        return Some((unit_end, count));
    }
    // `N times|occurrences total`
    if let Some((count, after_n)) = parse_en_number(chars, pos) {
        let count = valid_occurrences(count)?;
        let after_space = require_space(chars, after_n)?;
        let (_, unit_end) = match_any_word_ci(chars, after_space, &["occurrences", "times"])?;
        let after_unit = require_space(chars, unit_end)?;
        if let Some(total_end) = match_word_ci(chars, after_unit, "total") {
            return Some((total_end, count));
        }
    }
    None
}
