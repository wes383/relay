use crate::strings::types::*;

fn subtask_progress(done: usize, total: usize) -> String {
    let noun = if total == 1 { "subtask" } else { "subtasks" };
    format!("{done}/{total} {noun}")
}
fn priority_aria(label: &str) -> String {
    format!("Priority {label}")
}
fn complete_priority_aria(label: &str) -> String {
    format!("Mark as complete, priority {label}")
}
fn view_date_aria(date: &str) -> String {
    format!("View {date}")
}
fn task_group_aria(label: &str) -> String {
    format!("{label} tasks")
}
fn board_aria(label: &str) -> String {
    format!("{label} board")
}
fn expand_group(label: &str) -> String {
    format!("Expand “{label}”")
}
fn collapse_group(label: &str) -> String {
    format!("Collapse “{label}”")
}
fn add_to_group(label: &str) -> String {
    format!("Add task to “{label}”")
}
fn current_aria(name: &str) -> String {
    format!("Language: {name}")
}
fn list_actions(name: &str) -> String {
    format!("List actions for {name}")
}
fn sort_aria(label: &str) -> String {
    format!("Sort: {label}")
}
fn group_aria(label: &str) -> String {
    format!("Group: {label}")
}
fn delete_task_desc(title: &str) -> String {
    format!("“{title}” will be removed. This can’t be undone.")
}
fn delete_list_with_tasks(name: &str, count: usize) -> String {
    let noun = if count == 1 { "task" } else { "tasks" };
    format!("“{name}” and its {count} {noun} will be deleted. This can’t be undone.")
}
fn delete_list_desc(name: &str) -> String {
    format!("“{name}” will be removed. This can’t be undone.")
}

pub const DOCUMENT: DocumentMessages = DocumentMessages {
    title: "Relay — Move work forward",
    description: "Relay is a minimal, Linear-style task manager that helps you focus on what matters today.",
};

pub const COMMON: CommonMessages = CommonMessages {
    cancel: "Cancel",
    save: "Save",
    delete: "Delete",
    new_task: "New task",
    edit_task: "Edit task",
    delete_task: "Delete task",
    mark_complete: "Mark as complete",
    mark_incomplete: "Mark as incomplete",
    uncategorized: "Uncategorized",
    all_day: "All day",
    overdue: "Overdue",
    unscheduled: "Unscheduled",
    subtask_progress,
    priority_aria,
    complete_priority_aria,
    view_date_aria,
    task_group_aria,
    board_aria,
    expand_group,
    collapse_group,
    add_to_group,
};

pub const LANGUAGE: LanguageMessages = LanguageMessages {
    label: "Language",
    change_aria: "Change language",
    current_aria,
};

pub const SETTINGS: SettingsMessages = SettingsMessages {
    title: "Settings",
    language: "Language",
    theme: "Theme",
    theme_options: ThemeOptions {
        light: "Light",
        dark: "Dark",
        system: "System",
    },
    date_format: "Date format",
    date_format_options: DateFormatOptions {
        ymd: "YYYY/MM/DD",
        mdy: "MM/DD/YYYY",
        dmy: "DD/MM/YYYY",
    },
    time_format: "Time format",
    time_format_options: TimeFormatOptions {
        h24: "24-hour",
        h12: "12-hour",
    },
    week_start: "First day of week",
    week_start_options: WeekStartOptions {
        sunday: "Sunday",
        monday: "Monday",
        saturday: "Saturday",
    },
    open_on_launch: "Open on launch",
    open_on_launch_options: StartupViewOptions {
        all: "All",
        today: "Today",
        last_visited: "Last visited",
        list: "Specific list",
    },
    startup_list: "Startup list",
    default_layout: "Default layout",
    default_layout_options: LayoutOptions {
        list: "List",
        board: "Board",
        calendar: "Calendar",
    },
    close_to_tray: "Minimize to tray on close",
    launch_at_startup: "Launch at startup",
    global_quick_capture: "Global quick capture (Ctrl+Alt+Space)",
    export_data: "Export data",
    import_data: "Import data",
    export_action: "Export…",
    import_action: "Import…",
    version: "Version",
};

pub const SIDEBAR: SidebarMessages = SidebarMessages {
    expand: "Expand sidebar",
    collapse: "Collapse sidebar",
    nav_aria: "Task navigation",
    lists: "Lists",
    new_list: "New list",
    search: "Search",
    list_actions,
    rename_and_icon: "Rename and icon",
    delete_list: "Delete list",
    resize: "Resize sidebar",
    drag_expand: "Drag to expand sidebar",
};

pub const TOPBAR: TopbarMessages = TopbarMessages {
    open_menu_aria: "Open navigation menu",
    sort_fallback: "Sort",
    group_fallback: "Group",
    sort_aria,
    group_aria,
    search_aria: "Search",
    new_task_aria: "New task",
    window_minimize: "Minimize",
    window_maximize: "Maximize",
    window_restore: "Restore",
    window_close: "Close window",
    titlebar_count,
    history_back: "Back",
    history_forward: "Forward",
};

fn titlebar_count(count: usize) -> String {
    if count == 1 {
        "1 task".to_owned()
    } else {
        format!("{count} tasks")
    }
}

pub const WORKSPACE: WorkspaceMessages = WorkspaceMessages {
    resize_inspector: "Resize task details",
    navigation: "Navigation",
    close_nav: "Close navigation menu",
    task_details: "Task details",
    delete_task_title: "Delete task?",
    delete_task_desc,
    delete_list_title: "Delete list?",
    delete_list_with_tasks,
    delete_list_desc,
    search_title: "Search tasks",
    search_desc: "Search tasks by title or description",
    search_placeholder: "Search task titles or descriptions…",
    search_empty: "No matching tasks found",
    search_group: "Tasks",
};
