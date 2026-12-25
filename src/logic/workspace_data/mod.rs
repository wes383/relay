//! Workspace data, seed content and display helpers (from `workspace-data.ts`).

mod dates;
mod format;
mod options;
mod seed;
mod seed_defs;
mod sort;
mod type_defaults;
mod types;

pub use dates::{
    add_days, days_between, milliseconds_until_next_midnight, new_id, now_millis, to_date_key,
    today_key,
};
pub use format::{
    format_completed_long, format_completed_short, format_completed_short_on, format_created_long,
    format_created_short, format_created_short_on, format_due_long, format_due_short,
    format_due_short_on, get_task_status, is_overdue,
};
pub use options::{
    GroupByOption, PEOPLE, PriorityOption, SortOption, get_completed_sort_options,
    get_group_by_options, get_person, get_priority_option, get_priority_options, get_sort_options,
    get_workspace_nav, nav_label,
};
pub use seed::{create_initial_data, create_initial_data_with_clock, localize_seed_data};
pub(crate) use sort::compare_tasks;
pub use sort::{sort_done_tasks, sort_tasks, sort_tasks_owned};
pub use types::{
    AppData, GroupBy, ListIconKey, ListMeta, NavIconKey, NavId, NavItemMeta, PersonMeta,
    PersonTone, SortKey, Subtask, TabId, Task, TaskDraft, TaskPriority, TaskStatus, ViewMode,
};
