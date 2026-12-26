//! Low-level character scanning helpers: matching, boundaries, and spans.

use crate::logic::recurrence::MAX_RECURRENCE_INTERVAL;

/// ASCII alphanumeric characters form "words" for English boundary checks.
pub(crate) fn is_ascii_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric()
}

pub(crate) fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
    )
}

/// Returns true when a match at `pos` does not cut an ASCII word in half.
pub(crate) fn boundary_before(chars: &[char], pos: usize) -> bool {
    pos == 0 || !is_ascii_word(chars[pos - 1])
}

/// Returns true when `end` does not cut an ASCII word in half.
pub(crate) fn boundary_after(chars: &[char], end: usize) -> bool {
    end >= chars.len() || !is_ascii_word(chars[end])
}

/// Case-insensitive prefix test starting at char index `pos`.
pub(crate) fn starts_with_ci(chars: &[char], pos: usize, needle: &str) -> bool {
    for (index, expected) in (pos..).zip(needle.chars()) {
        let Some(&actual) = chars.get(index) else {
            return false;
        };
        if !chars_equal_ci(actual, expected) {
            return false;
        }
    }
    true
}

pub(crate) fn chars_equal_ci(a: char, b: char) -> bool {
    a == b || a.eq_ignore_ascii_case(&b)
}

/// Case-insensitive match of an ASCII word/phrase with word boundaries.
pub(crate) fn match_word_ci(chars: &[char], pos: usize, word: &str) -> Option<usize> {
    if !boundary_before(chars, pos) || !starts_with_ci(chars, pos, word) {
        return None;
    }
    let end = pos + word.chars().count();
    boundary_after(chars, end).then_some(end)
}

/// Match one of several words, preferring the longest.
pub(crate) fn match_any_word_ci(
    chars: &[char],
    pos: usize,
    words: &[&str],
) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (index, word) in words.iter().enumerate() {
        if let Some(end) = match_word_ci(chars, pos, word)
            && best.is_none_or(|(_, best_end)| end > best_end)
        {
            best = Some((index, end));
        }
    }
    best
}

/// Skip Unicode whitespace (and full-width spaces) forward from `pos`.
pub(crate) fn skip_spaces(chars: &[char], mut pos: usize) -> usize {
    while pos < chars.len() && chars[pos].is_whitespace() {
        pos += 1;
    }
    pos
}

/// Require at least one whitespace character; returns end or `None`.
pub(crate) fn require_space(chars: &[char], pos: usize) -> Option<usize> {
    let end = skip_spaces(chars, pos);
    (end > pos).then_some(end)
}

/// Ensure a match starts at a digit boundary (not mid-number).
pub(crate) fn digit_boundary_before(chars: &[char], pos: usize) -> bool {
    pos == 0 || !chars[pos - 1].is_ascii_digit()
}

/// Ensure a match ends at a digit boundary (not mid-number).
pub(crate) fn digit_boundary_after(chars: &[char], end: usize) -> bool {
    end >= chars.len() || !chars[end].is_ascii_digit()
}

/// True when every char in `start..end` is inside bounds and unmasked.
pub(crate) fn range_unmasked(masked: &[bool], start: usize, end: usize) -> bool {
    start <= end
        && end <= masked.len()
        && masked
            .get(start..end)
            .is_some_and(|slice| slice.iter().all(|flag| !*flag))
}

/// Clamp an interval into the recurrence module's supported range.
pub(crate) fn valid_interval(value: u32) -> Option<u32> {
    (1..=MAX_RECURRENCE_INTERVAL)
        .contains(&value)
        .then_some(value)
}

/// Clamp an occurrence count into the recurrence module's supported range.
pub(crate) fn valid_occurrences(value: u32) -> Option<u32> {
    (1..=crate::logic::recurrence::MAX_RECURRENCE_OCCURRENCES)
        .contains(&value)
        .then_some(value)
}
