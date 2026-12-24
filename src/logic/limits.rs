//! User-facing input length limits (counted in Unicode scalar values).

pub const MAX_LIST_NAME_CHARS: usize = 20;
pub const MAX_TASK_TITLE_CHARS: usize = 50;
pub const MAX_TASK_DESCRIPTION_CHARS: usize = 200;

/// Returns the first `max_chars` characters of `value`, never splitting a
/// multi-byte UTF-8 sequence.
pub fn clamp_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        value.to_string()
    } else {
        value.chars().take(max_chars).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_chars_keeps_short_values_unchanged() {
        assert_eq!(clamp_chars("Buy milk", 20), "Buy milk");
    }

    #[test]
    fn clamp_chars_counts_unicode_characters_not_bytes() {
        let input = "一二三四五六";
        assert_eq!(clamp_chars(input, 4), "一二三四");
        assert_eq!(clamp_chars(input, 4).chars().count(), 4);
        assert_eq!(clamp_chars("a😀b", 2), "a😀");
    }

    #[test]
    fn limits_match_documented_values() {
        assert_eq!(MAX_LIST_NAME_CHARS, 20);
        assert_eq!(MAX_TASK_TITLE_CHARS, 50);
        assert_eq!(MAX_TASK_DESCRIPTION_CHARS, 200);
    }
}
