//! Pure keyboard roving, typeahead, and focus-ring math (no Iced dependencies).

pub const TYPEAHEAD_RESET_MS: i64 = 600;

/// Moves roving highlight across enabled slots (`true` = selectable) with wrap.
///
/// Returns an index into `enabled` itself, so indices stay aligned with menu
/// entries (separators, labels, and disabled items simply have `false`).
pub fn move_enabled(enabled: &[bool], current: Option<usize>, delta: i32) -> Option<usize> {
    let slots: Vec<usize> = enabled
        .iter()
        .enumerate()
        .filter_map(|(index, &on)| on.then_some(index))
        .collect();
    if slots.is_empty() {
        return None;
    }
    if delta == 0 {
        return current
            .filter(|&index| enabled.get(index).copied() == Some(true))
            .or_else(|| slots.first().copied());
    }

    if let Some(pos) = current.and_then(|cur| slots.iter().position(|&s| s == cur)) {
        let len = slots.len() as i32;
        let next = (pos as i32 + delta).rem_euclid(len) as usize;
        return Some(slots[next]);
    }

    // Current is None or points to a non-selectable row: step from its position.
    match current {
        None => {
            if delta > 0 {
                slots.first().copied()
            } else {
                slots.last().copied()
            }
        }
        Some(cur) if delta > 0 => slots
            .iter()
            .copied()
            .find(|&s| s > cur)
            .or_else(|| slots.first().copied()),
        Some(cur) => slots
            .iter()
            .rev()
            .copied()
            .find(|&s| s < cur)
            .or_else(|| slots.last().copied()),
    }
}

/// Builds the next typeahead buffer, resetting after a pause.
pub fn next_typeahead_buffer(previous: &str, typed: char, elapsed_ms: i64) -> String {
    if !(0..=TYPEAHEAD_RESET_MS).contains(&elapsed_ms) || previous.is_empty() {
        return typed.to_string();
    }
    let mut next = previous.to_owned();
    next.push(typed);
    next
}

/// Finds the next enabled label matching the typeahead buffer.
///
/// `slots` holds `(entry_index, label)` for selectable entries in visual order.
/// Repeating the same character cycles through all options starting with it.
pub fn typeahead_index(
    slots: &[(usize, &str)],
    buffer: &str,
    current: Option<usize>,
) -> Option<usize> {
    if buffer.is_empty() || slots.is_empty() {
        return None;
    }
    let lower = buffer.to_lowercase();
    let first_char: String = lower.chars().next()?.to_lowercase().collect();
    let needle = if lower.chars().count() > 1 && lower.chars().all(|c| c.to_string() == first_char)
    {
        first_char
    } else {
        lower
    };

    let matches: Vec<usize> = slots
        .iter()
        .enumerate()
        .filter_map(|(pos, (_, label))| label.to_lowercase().starts_with(&needle).then_some(pos))
        .collect();
    if matches.is_empty() {
        return None;
    }
    let Some(cur) = current else {
        return Some(slots[matches[0]].0);
    };
    let cur_pos = slots.iter().position(|(idx, _)| *idx == cur)?;
    let next_pos = matches
        .iter()
        .copied()
        .find(|&pos| pos > cur_pos)
        .unwrap_or(matches[0]);
    Some(slots[next_pos].0)
}

/// Steps a bounded focus ring (modal input cycle) with wrap-around.
pub fn next_ring_index(len: usize, current: Option<usize>, backwards: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match current {
        None => Some(if backwards { len - 1 } else { 0 }),
        Some(index) => {
            let index = index % len;
            Some(if backwards {
                (index + len - 1) % len
            } else {
                (index + 1) % len
            })
        }
    }
}
