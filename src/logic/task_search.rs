//! Pure task search used by the command palette.

use super::workspace_data::Task;

/// Filters tasks by title/description. Every whitespace-separated term must
/// match either field, case-insensitively; an empty query returns all tasks.
pub fn search_tasks<'a>(tasks: &'a [Task], query: &str) -> Vec<&'a Task> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return tasks.iter().collect();
    }
    tasks
        .iter()
        .filter(|task| {
            let title = task.title.to_lowercase();
            let description = task.description.to_lowercase();
            terms
                .iter()
                .all(|term| title.contains(term) || description.contains(term))
        })
        .collect()
}
