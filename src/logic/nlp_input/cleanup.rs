//! Title cleanup: drop consumed spans, collapse whitespace, trim separators.

use crate::logic::limits::{MAX_TASK_TITLE_CHARS, clamp_chars};

use super::types::{CharSpan, ParsedSpan, ParsedSpanKind};

fn is_edge_separator(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            ',' | '，' | '、' | ';' | '；' | ':' | '：' | '|' | '｜' | '-' | '–' | '—' | '~' | '·'
        )
}

/// Build the cleaned title and byte-offset spans from consumed char spans.
/// Returns `(title, spans)`; `title` may be empty when all text was consumed.
pub(crate) fn build_title(
    chars: &[char],
    consumed: &[(CharSpan, ParsedSpanKind)],
    byte_offsets: &[usize],
) -> (String, Vec<ParsedSpan>) {
    let mut excluded = vec![false; chars.len()];
    for (span, _) in consumed {
        let end = span.end.min(chars.len());
        for flag in excluded
            .iter_mut()
            .skip(span.start.min(end))
            .take(end.saturating_sub(span.start))
        {
            *flag = true;
        }
    }
    let mut raw = String::new();
    for (index, ch) in chars.iter().enumerate() {
        if excluded[index] {
            continue;
        }
        if ch.is_whitespace() {
            if !raw.is_empty() && !raw.ends_with(' ') {
                raw.push(' ');
            }
        } else {
            raw.push(*ch);
        }
    }
    let trimmed = raw.trim_matches(is_edge_separator);
    let title = clamp_chars(trimmed, MAX_TASK_TITLE_CHARS);

    let mut ordered: Vec<&(CharSpan, ParsedSpanKind)> = consumed.iter().collect();
    ordered.sort_by_key(|(span, _)| (span.start, span.end));
    let spans = ordered
        .into_iter()
        .filter(|(span, _)| span.end > span.start && span.end <= chars.len())
        .map(|(span, kind)| ParsedSpan {
            start: byte_offsets[span.start],
            end: byte_offsets[span.end],
            kind: *kind,
        })
        .collect();
    (title, spans)
}

/// Fallback title used when all text was consumed by syntax.
pub(crate) fn fallback_title(input: &str) -> String {
    let collapsed = input.split_whitespace().collect::<Vec<_>>().join(" ");
    clamp_chars(collapsed.trim(), MAX_TASK_TITLE_CHARS)
}
