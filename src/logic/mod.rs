//! Pure business logic ported 1:1 from `src/components/relay/*.ts`.
//!
//! No module in this tree performs IO, reads global state, or depends on Iced.

pub mod animation;
pub mod batch;
pub mod calendar;
pub mod clock;
pub mod command_palette;
pub mod context_menu;
pub mod date_format;
pub mod date_key;
pub mod date_picker;
pub mod drag;
pub mod i18n;
pub mod ime;
pub mod keyboard;
pub mod layout;
pub mod limits;
pub mod navigation_history;
pub mod nlp_input;
pub mod overlay;
pub mod persistence;
pub mod quick_add;
pub mod quick_date_options;
pub mod recurrence;
pub mod reminder;
pub mod screenshot;
pub mod sidebar;
pub mod startup;
pub mod task_mutations;
pub mod task_row;
pub mod task_search;
pub mod theme;
pub mod time_format;
pub mod titlebar;
pub mod transfer;
pub mod week_start;
pub mod workspace_data;
pub mod workspace_view;

#[cfg(test)]
mod tests;
