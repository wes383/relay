//! Lightweight text fitting helpers for the canvas drag preview.

/// Approximate rendered width using Inter metrics (ASCII) and full-width CJK.
pub(super) fn approx_width(content: &str, size: f32) -> f32 {
    content.chars().map(|ch| char_width(ch, size)).sum()
}

fn char_width(ch: char, size: f32) -> f32 {
    if ch.is_ascii() {
        if ch == ' ' { 0.33 * size } else { 0.62 * size }
    } else {
        size
    }
}

pub(super) fn flatten(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let mut pending_space = false;
    for ch in content.chars() {
        if matches!(
            ch,
            '\n' | '\r' | '\t' | '\u{000B}' | '\u{000C}' | '\u{2028}' | '\u{2029}'
        ) {
            pending_space = !result.is_empty();
        } else {
            if pending_space {
                result.push(' ');
                pending_space = false;
            }
            result.push(ch);
        }
    }
    result.trim().to_owned()
}

pub(super) fn truncate_line(content: &str, max_width: f32, size: f32) -> String {
    if approx_width(content, size) <= max_width {
        return content.to_owned();
    }
    let ellipsis = "…";
    let ellipsis_width = approx_width(ellipsis, size);
    if ellipsis_width > max_width {
        return String::new();
    }
    let budget = max_width - ellipsis_width;
    let mut result = String::new();
    let mut width = 0.0;
    for ch in content.chars() {
        let next = char_width(ch, size);
        if width + next > budget {
            break;
        }
        result.push(ch);
        width += next;
    }
    while result.ends_with(' ') {
        result.pop();
    }
    result.push('…');
    result
}

pub(super) fn wrap_two_lines(content: &str, max_width: f32, size: f32) -> Vec<String> {
    if content.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = content.chars().collect();
    let mut lines = Vec::new();
    let mut index = 0;
    while index < chars.len() && lines.len() < 2 {
        if lines.len() == 1 {
            let remaining: String = chars[index..].iter().collect();
            lines.push(truncate_line(&remaining, max_width, size));
            break;
        }
        let mut end = index;
        let mut width = 0.0;
        while end < chars.len() {
            let next = char_width(chars[end], size);
            if width + next > max_width && end > index {
                break;
            }
            width += next;
            end += 1;
        }
        if end == chars.len() {
            let line: String = chars[index..end].iter().collect();
            lines.push(line.trim_end().to_owned());
            break;
        }
        let line: String = chars[index..end].iter().collect();
        lines.push(line.trim_end().to_owned());
        index = end;
        while index < chars.len() && chars[index] == ' ' {
            index += 1;
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_line_respects_budget_and_adds_ellipsis() {
        let result = truncate_line("hello world", 45.0, 10.0);
        assert!(result.ends_with('…'));
        assert!(approx_width(&result, 10.0) <= 45.0);
        assert_eq!(truncate_line("short", 100.0, 10.0), "short");
        assert_eq!(truncate_line("abc", 2.0, 10.0), "");
    }

    #[test]
    fn wrap_two_lines_breaks_and_truncates_second_line() {
        let lines = wrap_two_lines("abcdefghij klmnopqrst uvwxyz", 40.0, 10.0);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('…'));
        let short = wrap_two_lines("hello", 100.0, 10.0);
        assert_eq!(short, vec!["hello".to_owned()]);
        let medium = wrap_two_lines("hello world", 40.0, 10.0);
        assert_eq!(medium.len(), 2);
        assert_eq!(medium[0], "hello");
        assert_eq!(medium[1], "world");
    }

    #[test]
    fn flatten_collapses_whitespace() {
        assert_eq!(flatten("  alpha\n\tbeta  "), "alpha beta");
        assert_eq!(flatten("中文\n描述"), "中文 描述");
    }
}
