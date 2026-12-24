//! Pure task search used by the command palette.

use super::workspace_data::Task;

/// Indices of tasks matching all whitespace-separated terms case-insensitively.
pub fn search_task_indices(tasks: &[Task], query: &str) -> Vec<usize> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return (0..tasks.len()).collect();
    }
    tasks
        .iter()
        .enumerate()
        .filter(|(_, task)| {
            let title = task.title.to_lowercase();
            if terms.iter().all(|term| title.contains(term)) {
                return true;
            }
            if task.description.is_empty() {
                return false;
            }
            let description = task.description.to_lowercase();
            terms
                .iter()
                .all(|term| title.contains(term) || description.contains(term))
        })
        .map(|(index, _)| index)
        .collect()
}

/// Filters tasks by title/description. Every whitespace-separated term must
/// match either field, case-insensitively; an empty query returns all tasks.
pub fn search_tasks<'a>(tasks: &'a [Task], query: &str) -> Vec<&'a Task> {
    search_task_indices(tasks, query)
        .into_iter()
        .map(|index| &tasks[index])
        .collect()
}
