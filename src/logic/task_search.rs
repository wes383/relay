//! Pure task search used by the command palette.

use std::borrow::Cow;

use super::workspace_data::Task;

/// Indices of tasks matching all whitespace-separated terms case-insensitively.
///
/// Fields and terms that are already lowercase (ASCII lowercase or caseless
/// scripts such as CJK) are matched in place; only text whose lowercase form
/// differs allocates a lowered copy.
pub fn search_task_indices(tasks: &[Task], query: &str) -> Vec<usize> {
    let terms: Vec<Cow<'_, str>> = query.split_whitespace().map(lowercase_cow).collect();
    if terms.is_empty() {
        return (0..tasks.len()).collect();
    }
    let mut matches = Vec::new();
    for (index, task) in tasks.iter().enumerate() {
        let title = lowercase_cow(&task.title);
        if terms.iter().all(|term| title.contains(term.as_ref())) {
            matches.push(index);
            continue;
        }
        if task.description.is_empty() {
            continue;
        }
        let description = lowercase_cow(&task.description);
        if terms
            .iter()
            .all(|term| title.contains(term.as_ref()) || description.contains(term.as_ref()))
        {
            matches.push(index);
        }
    }
    matches
}

fn lowercase_cow(text: &str) -> Cow<'_, str> {
    if is_lowercase_stable(text) {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.to_lowercase())
    }
}

/// True when the string-level `to_lowercase()` mapping would leave `text`
/// unchanged, so matching can borrow `text` directly.
fn is_lowercase_stable(text: &str) -> bool {
    text.chars()
        .all(|ch| ch.to_lowercase().eq(std::iter::once(ch)))
}

/// Filters tasks by title/description. Every whitespace-separated term must
/// match either field, case-insensitively; an empty query returns all tasks.
pub fn search_tasks<'a>(tasks: &'a [Task], query: &str) -> Vec<&'a Task> {
    search_task_indices(tasks, query)
        .into_iter()
        .map(|index| &tasks[index])
        .collect()
}
