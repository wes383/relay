//! Task sorting for active and completed lists.

use std::borrow::Borrow;
use std::cmp::Ordering;

use super::types::{SortKey, Task};

pub fn sort_done_tasks<T: Borrow<Task> + Clone>(tasks: &[T], sort_by: SortKey) -> Vec<T> {
    if sort_by == SortKey::Due {
        let mut sorted = tasks.to_vec();
        sorted.sort_by(|a, b| {
            let a_due = a.borrow().due_date.as_deref().unwrap_or("");
            let b_due = b.borrow().due_date.as_deref().unwrap_or("");
            b_due.cmp(a_due)
        });
        return sorted;
    }
    sort_tasks(tasks, sort_by)
}

pub fn sort_tasks<T: Borrow<Task> + Clone>(tasks: &[T], sort_by: SortKey) -> Vec<T> {
    let mut sorted = tasks.to_vec();
    sorted.sort_by(|a, b| compare_tasks(a.borrow(), b.borrow(), sort_by));
    sorted
}

/// Sorts an already-owned task vector in place, avoiding an extra copy when the
/// caller collected the tasks into a fresh `Vec` (priority/list groups).
pub fn sort_tasks_owned<T: Borrow<Task>>(mut tasks: Vec<T>, sort_by: SortKey) -> Vec<T> {
    tasks.sort_by(|a, b| compare_tasks(a.borrow(), b.borrow(), sort_by));
    tasks
}

pub(crate) fn compare_tasks(a: &Task, b: &Task, sort_by: SortKey) -> Ordering {
    match sort_by {
        SortKey::Completed => {
            let by_completed = b
                .completed_at
                .unwrap_or(0)
                .cmp(&a.completed_at.unwrap_or(0));
            if by_completed != Ordering::Equal {
                return by_completed;
            }
            b.created_at.cmp(&a.created_at)
        }
        SortKey::Due => {
            let a_date = a.due_date.as_deref().unwrap_or("9999-12-31");
            let b_date = b.due_date.as_deref().unwrap_or("9999-12-31");
            if a_date != b_date {
                return a_date.cmp(b_date);
            }
            let a_time = a.due_time.as_deref().unwrap_or("99:99");
            let b_time = b.due_time.as_deref().unwrap_or("99:99");
            if a_time != b_time {
                return a_time.cmp(b_time);
            }
            a.created_at.cmp(&b.created_at)
        }
        SortKey::Created => b.created_at.cmp(&a.created_at),
        // JavaScript uses `localeCompare("zh-Hans-CN")` here; standard code-point order is
        // used until a pinyin collation is confirmed (see docs/DEVIATIONS.md).
        SortKey::Title => a.title.cmp(&b.title),
    }
}
