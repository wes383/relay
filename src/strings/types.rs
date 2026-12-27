//! Typed shape of the bilingual message catalog.

#[derive(Debug, Clone, Copy)]
pub struct Messages {
    pub document: DocumentMessages,
    pub common: CommonMessages,
    pub language: LanguageMessages,
    pub settings: SettingsMessages,
    pub sidebar: SidebarMessages,
    pub topbar: TopbarMessages,
    pub workspace: WorkspaceMessages,
    pub task_list: TaskListMessages,
    pub calendar: CalendarMessages,
    pub day_panel: DayPanelMessages,
    pub inspector: InspectorMessages,
    pub dialogs: DialogsMessages,
    pub date_picker: DatePickerMessages,
    pub reminder: ReminderMessages,
    pub recurrence_controls: RecurrenceControlsMessages,
    pub context_menu: ContextMenuMessages,
    pub quick_add: QuickAddMessages,
    pub batch: BatchMessages,
    pub transfer: TransferMessages,
    pub tray: TrayMessages,
    pub toast: ToastMessages,
    pub storage: StorageMessages,
}

#[derive(Debug, Clone, Copy)]
pub struct DocumentMessages {
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct CommonMessages {
    pub cancel: &'static str,
    pub save: &'static str,
    pub delete: &'static str,
    pub new_task: &'static str,
    pub edit_task: &'static str,
    pub delete_task: &'static str,
    pub mark_complete: &'static str,
    pub mark_incomplete: &'static str,
    pub uncategorized: &'static str,
    pub all_day: &'static str,
    pub overdue: &'static str,
    pub unscheduled: &'static str,
    pub subtask_progress: fn(usize, usize) -> String,
    pub priority_aria: fn(&str) -> String,
    pub complete_priority_aria: fn(&str) -> String,
    pub view_date_aria: fn(&str) -> String,
    pub task_group_aria: fn(&str) -> String,
    pub board_aria: fn(&str) -> String,
    pub expand_group: fn(&str) -> String,
    pub collapse_group: fn(&str) -> String,
    pub add_to_group: fn(&str) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct LanguageMessages {
    pub label: &'static str,
    pub change_aria: &'static str,
    pub current_aria: fn(&str) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeOptions {
    pub light: &'static str,
    pub dark: &'static str,
    pub system: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DateFormatOptions {
    pub ymd: &'static str,
    pub mdy: &'static str,
    pub dmy: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct TimeFormatOptions {
    pub h24: &'static str,
    pub h12: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct WeekStartOptions {
    pub sunday: &'static str,
    pub monday: &'static str,
    pub saturday: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct StartupViewOptions {
    pub all: &'static str,
    pub today: &'static str,
    pub last_visited: &'static str,
    pub list: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct LayoutOptions {
    pub list: &'static str,
    pub board: &'static str,
    pub calendar: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct SettingsMessages {
    pub title: &'static str,
    pub language: &'static str,
    pub theme: &'static str,
    pub theme_options: ThemeOptions,
    pub date_format: &'static str,
    pub date_format_options: DateFormatOptions,
    pub time_format: &'static str,
    pub time_format_options: TimeFormatOptions,
    pub week_start: &'static str,
    pub week_start_options: WeekStartOptions,
    pub open_on_launch: &'static str,
    pub open_on_launch_options: StartupViewOptions,
    pub startup_list: &'static str,
    pub default_layout: &'static str,
    pub default_layout_options: LayoutOptions,
    pub close_to_tray: &'static str,
    pub launch_at_startup: &'static str,
    pub global_quick_capture: &'static str,
    pub export_data: &'static str,
    pub import_data: &'static str,
    pub export_action: &'static str,
    pub import_action: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct SidebarMessages {
    pub expand: &'static str,
    pub collapse: &'static str,
    pub nav_aria: &'static str,
    pub lists: &'static str,
    pub new_list: &'static str,
    pub search: &'static str,
    pub list_actions: fn(&str) -> String,
    pub rename_and_icon: &'static str,
    pub delete_list: &'static str,
    pub resize: &'static str,
    pub drag_expand: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct TopbarMessages {
    pub open_menu_aria: &'static str,
    pub sort_fallback: &'static str,
    pub group_fallback: &'static str,
    pub sort_aria: fn(&str) -> String,
    pub group_aria: fn(&str) -> String,
    pub search_aria: &'static str,
    pub new_task_aria: &'static str,
    pub window_minimize: &'static str,
    pub window_maximize: &'static str,
    pub window_restore: &'static str,
    pub window_close: &'static str,
    pub titlebar_count: fn(usize) -> String,
    pub history_back: &'static str,
    pub history_forward: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct WorkspaceMessages {
    pub resize_inspector: &'static str,
    pub navigation: &'static str,
    pub close_nav: &'static str,
    pub task_details: &'static str,
    pub delete_task_title: &'static str,
    pub delete_task_desc: fn(&str) -> String,
    pub delete_list_title: &'static str,
    pub delete_list_with_tasks: fn(&str, usize) -> String,
    pub delete_list_desc: fn(&str) -> String,
    pub search_title: &'static str,
    pub search_desc: &'static str,
    pub search_placeholder: &'static str,
    pub search_empty: &'static str,
    pub search_group: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskListMessages {
    pub filter_aria: &'static str,
    pub group_by_label: &'static str,
    pub sort_by_label: &'static str,
    pub list_view: &'static str,
    pub board_view: &'static str,
    pub timeline: &'static str,
    pub calendar_view: &'static str,
    pub board_empty: &'static str,
    pub completed_empty_title: &'static str,
    pub completed_empty_desc: &'static str,
    pub empty_title: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct CalendarModes {
    pub month: &'static str,
    pub week: &'static str,
    pub day: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct CalendarMessages {
    pub modes: CalendarModes,
    pub today: &'static str,
    pub prev_month: &'static str,
    pub prev_week: &'static str,
    pub prev_day: &'static str,
    pub next_month: &'static str,
    pub next_week: &'static str,
    pub next_day: &'static str,
    pub unscheduled: &'static str,
    pub unscheduled_tasks: &'static str,
    pub granularity_aria: &'static str,
    pub more: fn(usize) -> String,
    pub task_count: fn(usize) -> String,
    pub all_day_date: fn(&str) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct DayPanelMessages {
    pub aria: &'static str,
    pub title: &'static str,
    pub close: &'static str,
    pub count: fn(usize) -> String,
    pub empty: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct InspectorMessages {
    pub aria: &'static str,
    pub title: &'static str,
    pub more_actions: &'static str,
    pub close: &'static str,
    pub empty: &'static str,
    pub list: &'static str,
    pub priority: &'static str,
    pub due_date: &'static str,
    pub repeat: &'static str,
    pub completed_at: &'static str,
    pub subtasks: &'static str,
    pub progress_aria: fn(usize, usize) -> String,
    pub delete_subtask_aria: fn(&str) -> String,
    pub add_subtask_placeholder: &'static str,
    pub new_subtask_aria: &'static str,
    pub add_subtask_aria: &'static str,
    pub add_subtask: &'static str,
    pub edit_title_aria: &'static str,
    pub edit_description_aria: &'static str,
    pub description_placeholder: &'static str,
    pub no_description: &'static str,
    pub edit_property_aria: fn(&str) -> String,
    pub date: &'static str,
    pub time: &'static str,
    pub clear_date: &'static str,
    pub completed_date_time: &'static str,
    pub set_now: &'static str,
    pub select_days: &'static str,
    pub stop_condition: &'static str,
    pub end_date_error: &'static str,
}

mod content;
mod storage;
pub use content::*;
pub use storage::*;
