//! Immutable task and list mutations (from `task-mutations.ts`).

mod create;
mod edit;
mod group_drop;
mod lists;
mod toggle;

pub use create::create_task;
pub use edit::{
    add_subtask, delete_subtask, delete_task, edit_task, set_task_completed_at,
    set_task_description, set_task_due, set_task_list, set_task_priority, set_task_recurrence,
    set_task_title, toggle_subtask,
};
pub use group_drop::{TaskGroupDropOutcome, apply_task_group_drop, undo_task_group_drop};
pub use lists::{
    ListDropPosition, add_list, edit_list, remove_list, reorder_id_order, reorder_lists,
    restore_list_order,
};
pub use toggle::{TaskToggleOutcome, toggle_task_in_data, undo_task_toggle};

use crate::logic::workspace_data::{AppData, Task};

pub(crate) fn with_tasks(data: &AppData, tasks: Vec<Task>) -> AppData {
    AppData {
        lists: data.lists.clone(),
        tasks,
    }
}
