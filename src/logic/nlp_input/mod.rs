//! Offline, bilingual natural-language task input parser.
//!
//! The parser is a pure function: it recognizes explicit tokens (`#list`,
//! `p1`–`p4`), recurrence phrases, dates, times, and stop conditions, then
//! returns the cleaned title plus structured fields. No LLM, no IO, no Iced.

mod cleanup;
mod date_common;
mod date_en;
mod date_en_abs;
mod date_zh;
mod date_zh_abs;
mod datetime;
mod numbers;
mod recurrence;
mod recurrence_en;
mod recurrence_zh;
mod resolve;
mod scan;
mod stop;
mod time;
mod types;

pub use types::{ParseContext, ParsedSpan, ParsedSpanKind, ParsedTaskInput};

use crate::logic::date_key::{format_date_key, parse_date_key};
use crate::logic::limits::MAX_TASK_TITLE_CHARS;
use crate::logic::recurrence::RecurrenceRule;
use crate::logic::workspace_data::{ListMeta, TaskPriority};

use self::scan::{boundary_after, boundary_before, range_unmasked};
use self::types::{CharSpan, Env, RecurrenceSpec};

/// Parse a quick-add input into task fields and a cleaned title.
pub fn parse_task_input(input: &str, ctx: &ParseContext) -> ParsedTaskInput {
    let Some(today) = parse_date_key(ctx.today) else {
        return ParsedTaskInput {
            clean_title: crate::logic::limits::clamp_chars(input.trim(), MAX_TASK_TITLE_CHARS),
            ..Default::default()
        };
    };
    let env = Env {
        today,
        now_minutes: ctx.now_minutes.min(1439),
        week_start: ctx.week_start,
    };
    let chars: Vec<char> = input.chars().collect();
    let byte_offsets: Vec<usize> = input
        .char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(input.len()))
        .collect();
    let mut masked = vec![false; chars.len()];
    let mut consumed: Vec<(CharSpan, ParsedSpanKind)> = Vec::new();

    let (mut priority, mut list_id) = (None, None);
    scan_tokens(
        &chars,
        ctx.lists,
        &mut masked,
        &mut consumed,
        &mut priority,
        &mut list_id,
    );

    let (recurrence_spec, recurrence_span): (Option<RecurrenceSpec>, Option<CharSpan>) =
        scan_recurrence(&chars, &mut masked);

    let max_occurrences = if recurrence_spec.is_some() {
        scan_count(&chars, &mut masked, &mut consumed)
    } else {
        None
    };

    let scan = datetime::scan(&chars, &masked, &env, recurrence_spec.is_some());
    consumed.extend(scan.spans.iter().copied());

    let due_time = scan.time.map(format_minutes);
    let mut recurrence: Option<RecurrenceRule> = None;

    let mut due_date = if let (Some(spec), Some(span)) = (recurrence_spec.as_ref(), recurrence_span)
    {
        consumed.push((span, ParsedSpanKind::Recurrence));
        let stop_date = scan.stop.map(|(_, date)| date);
        if let Some(resolved) =
            resolve::resolve(spec, &env, scan.time, scan.date, stop_date, max_occurrences)
        {
            recurrence = Some(resolved.rule);
            if resolved.stop_valid
                && let Some((stop_span, _)) = scan.stop
            {
                consumed.push((stop_span, ParsedSpanKind::StopDate));
            }
            Some(resolved.due_date)
        } else {
            scan.date.map(format_date_key)
        }
    } else {
        scan.date.map(format_date_key)
    };

    if due_date.is_none() && scan.date.is_none() && scan.time.is_some() && recurrence.is_none() {
        // Time-only input: today if the time is still ahead, otherwise tomorrow.
        let minutes = scan.time.unwrap_or(0);
        let date = if minutes >= env.now_minutes {
            env.today
        } else {
            env.today + chrono::Duration::days(1)
        };
        due_date = Some(format_date_key(date));
    }

    let (mut clean_title, mut spans) = cleanup::build_title(&chars, &consumed, &byte_offsets);
    if clean_title.is_empty() {
        clean_title = cleanup::fallback_title(input);
        spans.clear();
    }
    ParsedTaskInput {
        clean_title,
        due_date,
        due_time,
        priority,
        list_id,
        recurrence,
        spans,
    }
}

fn format_minutes(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn match_priority(chars: &[char], pos: usize) -> Option<TaskPriority> {
    if !matches!(chars.get(pos), Some('p' | 'P')) {
        return None;
    }
    if !boundary_before(chars, pos) {
        return None;
    }
    let digit = *chars.get(pos + 1)?;
    let priority = match digit {
        '1' => TaskPriority::P1,
        '2' => TaskPriority::P2,
        '3' => TaskPriority::P3,
        '4' => TaskPriority::P4,
        _ => return None,
    };
    boundary_after(chars, pos + 2).then_some(priority)
}

fn match_list<'a>(
    chars: &[char],
    pos: usize,
    lists: &'a [ListMeta],
) -> Option<(usize, &'a ListMeta)> {
    if chars.get(pos) != Some(&'#') {
        return None;
    }
    let mut best: Option<(usize, &ListMeta)> = None;
    for list in lists {
        let name_chars: Vec<char> = list.name.chars().collect();
        if name_chars.is_empty() || pos + 1 + name_chars.len() > chars.len() {
            continue;
        }
        let candidate = &chars[pos + 1..pos + 1 + name_chars.len()];
        let equal = candidate
            .iter()
            .zip(name_chars.iter())
            .all(|(a, b)| scan::chars_equal_ci(*a, *b));
        if !equal {
            continue;
        }
        let end = pos + 1 + name_chars.len();
        if name_chars.last().is_some_and(|ch| scan::is_ascii_word(*ch))
            && end < chars.len()
            && scan::is_ascii_word(chars[end])
        {
            continue;
        }
        if best.is_none_or(|(best_end, _)| end > best_end) {
            best = Some((end, list));
        }
    }
    best
}

fn scan_tokens(
    chars: &[char],
    lists: &[ListMeta],
    masked: &mut [bool],
    consumed: &mut Vec<(CharSpan, ParsedSpanKind)>,
    priority: &mut Option<TaskPriority>,
    list_id: &mut Option<String>,
) {
    let mut pos = 0;
    while pos < chars.len() {
        if let Some(found) = match_priority(chars, pos) {
            let end = pos + 2;
            masked[pos..end].fill(true);
            consumed.push((CharSpan::new(pos, end), ParsedSpanKind::Priority));
            if priority.is_none() {
                *priority = Some(found);
            }
            pos = end;
            continue;
        }
        if chars[pos] == '#' && boundary_before(chars, pos) {
            if let Some((end, list)) = match_list(chars, pos, lists) {
                masked[pos..end].fill(true);
                consumed.push((CharSpan::new(pos, end), ParsedSpanKind::List));
                if list_id.is_none() {
                    *list_id = Some(list.id.clone());
                }
                pos = end;
                continue;
            }
            // Unknown hashtag: mask the whole token so weekday/date words inside it
            // (e.g. "#Friday") never trigger date parsing.
            let mut end = pos + 1;
            while end < chars.len() && !chars[end].is_whitespace() {
                end += 1;
            }
            masked[pos..end].fill(true);
            pos = end;
            continue;
        }
        pos += 1;
    }
}

fn scan_recurrence(
    chars: &[char],
    masked: &mut [bool],
) -> (Option<RecurrenceSpec>, Option<CharSpan>) {
    let mut accepted: Option<(RecurrenceSpec, CharSpan)> = None;
    let mut pos = 0;
    while pos < chars.len() {
        if masked[pos] {
            pos += 1;
            continue;
        }
        let Some((end, spec)) = recurrence::match_at(chars, pos) else {
            pos += 1;
            continue;
        };
        if end > pos && range_unmasked(masked, pos, end) {
            masked[pos..end].fill(true);
            if accepted.is_none() {
                accepted = Some((spec, CharSpan::new(pos, end)));
            }
            pos = end;
        } else {
            pos += 1;
        }
    }
    match accepted {
        Some((spec, span)) => (Some(spec), Some(span)),
        None => (None, None),
    }
}

fn scan_count(
    chars: &[char],
    masked: &mut [bool],
    consumed: &mut Vec<(CharSpan, ParsedSpanKind)>,
) -> Option<u32> {
    let mut found = None;
    let mut pos = 0;
    while pos < chars.len() {
        if masked[pos] {
            pos += 1;
            continue;
        }
        if let Some((end, count)) = stop::match_count_at(chars, pos)
            && end > pos
            && range_unmasked(masked, pos, end)
        {
            if found.is_none() {
                found = Some(count);
                consumed.push((CharSpan::new(pos, end), ParsedSpanKind::StopCount));
                masked[pos..end].fill(true);
            }
            pos = end;
            continue;
        }
        pos += 1;
    }
    found
}
