use crate::strings::types::*;

fn calendar_more(count: usize) -> String {
    format!("+{count} more")
}
fn calendar_task_count(count: usize) -> String {
    let noun = if count == 1 { "task" } else { "tasks" };
    format!("{count} {noun}")
}
fn all_day_date(date_label: &str) -> String {
    format!("{date_label} · All day")
}
fn day_count(total: usize) -> String {
    let noun = if total == 1 { "task" } else { "tasks" };
    format!("{total} {noun}")
}
fn progress_aria(done: usize, total: usize) -> String {
    format!("Subtasks completed {done} / {total}")
}
fn delete_subtask_aria(title: &str) -> String {
    format!("Delete subtask: {title}")
}
fn edit_property_aria(label: &str) -> String {
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => {
            let first = first.to_lowercase().collect::<String>();
            format!("Edit {first}{}", chars.as_str())
        }
        None => "Edit ".to_owned(),
    }
}

pub const TASK_LIST: TaskListMessages = TaskListMessages {
    filter_aria: "Task filters",
    group_by_label: "Group by",
    sort_by_label: "Sort by",
    list_view: "List view",
    board_view: "Board view",
    timeline: "Timeline",
    calendar_view: "Calendar view",
    board_empty: "No tasks",
    completed_empty_title: "No completed tasks yet",
    completed_empty_desc: "Tasks you complete will show up here.",
    empty_title: "No tasks here yet",
};

pub const CALENDAR: CalendarMessages = CalendarMessages {
    modes: CalendarModes {
        month: "Month",
        week: "Week",
        day: "Day",
    },
    today: "Today",
    prev_month: "Previous month",
    prev_week: "Previous week",
    prev_day: "Previous day",
    next_month: "Next month",
    next_week: "Next week",
    next_day: "Next day",
    unscheduled: "Unscheduled",
    unscheduled_tasks: "Unscheduled tasks",
    granularity_aria: "Calendar view granularity",
    more: calendar_more,
    task_count: calendar_task_count,
    all_day_date,
};

pub const DAY_PANEL: DayPanelMessages = DayPanelMessages {
    aria: "Tasks for the selected day",
    title: "Day tasks",
    close: "Close details",
    count: day_count,
    empty: "No tasks on this day",
};

pub const INSPECTOR: InspectorMessages = InspectorMessages {
    aria: "Task details",
    title: "Task details",
    more_actions: "More actions",
    close: "Close details",
    empty: "Select a task to view details",
    list: "List",
    priority: "Priority",
    due_date: "Due date",
    repeat: "Repeat",
    completed_at: "Completed at",
    subtasks: "Subtasks",
    progress_aria,
    delete_subtask_aria,
    add_subtask_placeholder: "Add a subtask and press Enter",
    new_subtask_aria: "New subtask title",
    add_subtask_aria: "Add subtask",
    add_subtask: "Add subtask",
    edit_title_aria: "Edit title",
    edit_description_aria: "Edit description",
    description_placeholder: "Add context, steps, or a reminder…",
    no_description: "No description",
    edit_property_aria,
    date: "Date",
    time: "Time",
    clear_date: "Clear date",
    completed_date_time: "Completed date & time",
    set_now: "Set to now",
    select_days: "Select days",
    stop_condition: "Ends",
    end_date_error: "End date can’t be earlier than the due date.",
};

pub const DIALOGS: DialogsMessages = DialogsMessages {
    create_title: "New task",
    edit_title: "Edit task",
    create_desc: "Capture something to get done and add details later.",
    edit_desc: "Update task details; changes take effect as soon as you save.",
    title_label: "Title",
    title_placeholder: "e.g., Organize this week’s reading notes",
    description_label: "Description",
    description_placeholder: "Add context, steps, or a reminder…",
    list_label: "List",
    list_placeholder: "Select a list",
    repeat_label: "Repeat",
    repeat_placeholder: "Select repeat",
    select_days: "Select days",
    stop_condition: "Ends",
    repeat_no_due_hint: "No due date set; it will be set to today when saved.",
    priority_label: "Priority",
    create_submit: "Create task",
    save_submit: "Save changes",
    title_required_error: "Enter a task title",
    select_end_date_error: "Select an end date for the repeat",
    end_date_before_due_error: "End date can’t be earlier than the due date",
    check_repeat_stop_error: "Check the repeat end condition",
    invalid_due_error: "Enter a valid due date and time",
    create_list_title: "New list",
    edit_list_title: "Edit list",
    list_desc: "Name your list and pick a line icon.",
    list_name_label: "List name",
    list_name_placeholder: "e.g., Reading / Travel / Side project",
    list_name_required_error: "Enter a list name",
    icon_label: "Icon",
    create_list_submit: "Create list",
};

pub const DATE_PICKER: DatePickerMessages = DatePickerMessages {
    clear_date: "Clear date",
    time: "Time",
    clear_time: "Clear time",
    due_date: "Due date",
    select_date: "Select date",
    period_am: "AM",
    period_pm: "PM",
    hour_column_label: "HH",
    minute_column_label: "MM",
    quick_today: "Today",
    quick_tomorrow: "Tomorrow",
    quick_day_after_tomorrow: "In 2 days",
    quick_weekend: "Weekend",
    quick_next_monday: "Next Mon",
    quick_yesterday: "Yesterday",
    quick_two_days_ago: "2 days ago",
};

fn reminder_minutes_before(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    match (hours, rest) {
        (0, _) if minutes == 1 => "1 minute before".to_owned(),
        (0, _) => format!("{minutes} minutes before"),
        (1, 0) => "1 hour before".to_owned(),
        (h, 0) => format!("{h} hours before"),
        (1, 1) => "1 hour 1 minute before".to_owned(),
        (1, m) => format!("1 hour {m} minutes before"),
        (h, 1) => format!("{h} hours 1 minute before"),
        (h, m) => format!("{h} hours {m} minutes before"),
    }
}
fn reminder_due_in(minutes: u32) -> String {
    if minutes == 1 {
        "Due in 1 minute".to_owned()
    } else {
        format!("Due in {minutes} minutes")
    }
}

pub const REMINDER: ReminderMessages = ReminderMessages {
    label: "Reminder",
    none: "No reminder",
    at_due_time: "At due time",
    minutes_before: reminder_minutes_before,
    custom_minutes_placeholder: "Minutes before (1–10080)",
    custom_option: "Custom…",
    custom_invalid_error: "Enter a number of minutes from 1 to 10080",
    needs_time: "Set a due time to add a reminder",
    needs_time_hint: "Set a due date and time first, then add a reminder.",
    due_now: "Due now",
    due_in: reminder_due_in,
};

pub const RECURRENCE_CONTROLS: RecurrenceControlsMessages = RecurrenceControlsMessages {
    unit_picker_aria: "Repeat interval unit",
    weekdays_aria: "Select days of the week (multiple)",
    stop_aria: "Repeat end condition",
    end_date_aria: "Choose repeat end date",
    select_end_date_placeholder: "Select end date",
    end_date_hint: "Stops repeating once the next date would pass this day.",
    count_before: "Stop after",
    count_after: "times",
    count_aria: "Total occurrences",
    count_hint: "The total includes the first task; no further repeat is created after the limit.",
    every: "Every",
    interval_aria: "Repeat interval",
};

pub const CONTEXT_MENU: ContextMenuMessages = ContextMenuMessages {
    set_priority: "Set priority",
    move_to_list: "Move to list",
    choose_list: "Choose a list",
    no_lists: "No lists yet",
};

pub const QUICK_ADD: QuickAddMessages = QuickAddMessages {
    window_title: "Quick capture",
    placeholder: "Add a task — try “tomorrow 3pm meeting #Work p1”",
    input_aria: "Quick add task",
    preview_label: "New task",
    preview_empty: "Type a title with optional date, repeat, #list, and p1–p4 priority",
    title_missing: "Enter a task title",
    submit: "Add",
    submit_aria: "Create task",
    open_details: "Details",
    enter_action: "to add",
    escape_action: "to close",
};

fn toast_completed_next(date: &str) -> String {
    format!("Completed · Next {date}")
}
fn toast_priority_changed(label: &str) -> String {
    format!("Priority changed to {label}")
}
fn toast_moved_to_list(label: &str) -> String {
    format!("Moved to “{label}” list")
}
fn toast_moved_to(label: &str) -> String {
    format!("Moved to “{label}”")
}
fn toast_batch_completed(count: usize) -> String {
    format!("Marked {count} tasks complete")
}
fn toast_batch_reopened(count: usize) -> String {
    format!("Marked {count} tasks incomplete")
}
fn toast_batch_priority(count: usize) -> String {
    format!("Updated priority for {count} tasks")
}
fn toast_batch_moved(count: usize) -> String {
    format!("Moved {count} tasks")
}
fn toast_batch_reminder(count: usize) -> String {
    format!("Updated reminders for {count} tasks")
}
fn toast_batch_deleted(count: usize) -> String {
    format!("Deleted {count} tasks")
}

pub const TOAST: ToastMessages = ToastMessages {
    undo: "Undo",
    completed_next: toast_completed_next,
    completed_recurrence_ended: "Completed · Repeat ended",
    completed: "Task completed",
    marked_incomplete: "Marked as incomplete",
    priority_changed: toast_priority_changed,
    moved_to_list: toast_moved_to_list,
    moved_to: toast_moved_to,
    batch_completed: toast_batch_completed,
    batch_reopened: toast_batch_reopened,
    batch_priority: toast_batch_priority,
    batch_moved: toast_batch_moved,
    batch_reminder: toast_batch_reminder,
    batch_deleted: toast_batch_deleted,
    exported: "Data exported",
    export_failed: "Export failed",
    imported: "Data imported",
    import_failed: "Import failed",
    hotkey_failed: "Could not register the global hotkey; it may be in use",
    autostart_failed: "Could not update launch at startup",
};
