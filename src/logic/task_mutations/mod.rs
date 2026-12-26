//! Immutable task and list mutations (from `task-mutations.ts`).

mod create;
mod edit;
mod edit_in_place;
mod group_drop;
mod lists;
mod toggle;

pub use create::{create_task, create_task_in_place};
pub use edit::{
    add_subtask, delete_subtask, delete_task, edit_task, set_task_completed_at,
    set_task_description, set_task_due, set_task_list, set_task_priority, set_task_recurrence,
    set_task_reminder, set_task_title, toggle_subtask,
};
pub use edit_in_place::{
    add_subtask_in_place, delete_subtask_in_place, delete_task_in_place, edit_task_in_place,
    set_task_completed_at_in_place, set_task_description_in_place, set_task_due_in_place,
    set_task_list_in_place, set_task_priority_in_place, set_task_recurrence_in_place,
    set_task_reminder_in_place, set_task_title_in_place, toggle_subtask_in_place,
};
pub use group_drop::{
    TaskGroupDropChange, TaskGroupDropOutcome, apply_task_group_drop,
    apply_task_group_drop_in_place, undo_task_group_drop, undo_task_group_drop_in_place,
};
pub use lists::{
    ListDropPosition, add_list, add_list_in_place, edit_list, edit_list_in_place, remove_list,
    remove_list_in_place, reorder_id_order, reorder_lists, restore_list_order,
};
pub use toggle::{
    TaskToggleChange, TaskToggleOutcome, toggle_task_in_data, toggle_task_in_place,
    undo_task_toggle, undo_task_toggle_in_place,
};
