//! Dialogs, date picker, recurrence controls, context menu, and toast copy types.

#[derive(Debug, Clone, Copy)]
pub struct DialogsMessages {
    pub create_title: &'static str,
    pub edit_title: &'static str,
    pub create_desc: &'static str,
    pub edit_desc: &'static str,
    pub title_label: &'static str,
    pub title_placeholder: &'static str,
    pub description_label: &'static str,
    pub description_placeholder: &'static str,
    pub list_label: &'static str,
    pub list_placeholder: &'static str,
    pub repeat_label: &'static str,
    pub repeat_placeholder: &'static str,
    pub select_days: &'static str,
    pub stop_condition: &'static str,
    pub repeat_no_due_hint: &'static str,
    pub priority_label: &'static str,
    pub create_submit: &'static str,
    pub save_submit: &'static str,
    pub title_required_error: &'static str,
    pub select_end_date_error: &'static str,
    pub end_date_before_due_error: &'static str,
    pub check_repeat_stop_error: &'static str,
    pub invalid_due_error: &'static str,
    pub create_list_title: &'static str,
    pub edit_list_title: &'static str,
    pub list_desc: &'static str,
    pub list_name_label: &'static str,
    pub list_name_placeholder: &'static str,
    pub list_name_required_error: &'static str,
    pub icon_label: &'static str,
    pub create_list_submit: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DatePickerMessages {
    pub clear_date: &'static str,
    pub time: &'static str,
    pub clear_time: &'static str,
    pub due_date: &'static str,
    pub select_date: &'static str,
    pub period_am: &'static str,
    pub period_pm: &'static str,
    pub hour_column_label: &'static str,
    pub minute_column_label: &'static str,
    pub quick_today: &'static str,
    pub quick_tomorrow: &'static str,
    pub quick_day_after_tomorrow: &'static str,
    pub quick_weekend: &'static str,
    pub quick_next_monday: &'static str,
    pub quick_yesterday: &'static str,
    pub quick_two_days_ago: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ReminderMessages {
    pub label: &'static str,
    pub none: &'static str,
    pub at_due_time: &'static str,
    pub minutes_before: fn(u32) -> String,
    pub custom_minutes_placeholder: &'static str,
    pub custom_option: &'static str,
    pub custom_invalid_error: &'static str,
    pub needs_time: &'static str,
    pub needs_time_hint: &'static str,
    pub due_now: &'static str,
    pub due_in: fn(u32) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct RecurrenceControlsMessages {
    pub unit_picker_aria: &'static str,
    pub weekdays_aria: &'static str,
    pub stop_aria: &'static str,
    pub end_date_aria: &'static str,
    pub select_end_date_placeholder: &'static str,
    pub end_date_hint: &'static str,
    pub count_before: &'static str,
    pub count_after: &'static str,
    pub count_aria: &'static str,
    pub count_hint: &'static str,
    pub every: &'static str,
    pub interval_aria: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuMessages {
    pub set_priority: &'static str,
    pub move_to_list: &'static str,
    pub choose_list: &'static str,
    pub no_lists: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct QuickAddMessages {
    pub window_title: &'static str,
    pub placeholder: &'static str,
    pub input_aria: &'static str,
    pub preview_label: &'static str,
    pub preview_empty: &'static str,
    pub title_missing: &'static str,
    pub submit: &'static str,
    pub submit_aria: &'static str,
    pub open_details: &'static str,
    pub enter_action: &'static str,
    pub escape_action: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BatchMessages {
    pub selected: fn(usize) -> String,
    pub complete: &'static str,
    pub incomplete: &'static str,
    pub priority: &'static str,
    pub move_to_list: &'static str,
    pub delete: &'static str,
    pub clear: &'static str,
    pub delete_title: &'static str,
    pub delete_desc: fn(usize) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct TransferMessages {
    pub export_title: &'static str,
    pub import_title: &'static str,
    pub import_desc: fn(usize, usize) -> String,
    pub merge_hint: &'static str,
    pub merge: &'static str,
    pub replace: &'static str,
    pub replace_hint: &'static str,
    pub merge_result: fn(usize, usize) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct TrayMessages {
    pub open: &'static str,
    pub quick_capture: &'static str,
    pub quit: &'static str,
    pub tooltip: fn(usize) -> String,
}

#[derive(Debug, Clone, Copy)]
pub struct ToastMessages {
    pub undo: &'static str,
    pub completed_next: fn(&str) -> String,
    pub completed_recurrence_ended: &'static str,
    pub completed: &'static str,
    pub marked_incomplete: &'static str,
    pub priority_changed: fn(&str) -> String,
    pub moved_to_list: fn(&str) -> String,
    pub moved_to: fn(&str) -> String,
    pub batch_completed: fn(usize) -> String,
    pub batch_reopened: fn(usize) -> String,
    pub batch_priority: fn(usize) -> String,
    pub batch_moved: fn(usize) -> String,
    pub batch_deleted: fn(usize) -> String,
    pub exported: &'static str,
    pub export_failed: &'static str,
    pub imported: &'static str,
    pub import_failed: &'static str,
    pub hotkey_failed: &'static str,
    pub autostart_failed: &'static str,
}
