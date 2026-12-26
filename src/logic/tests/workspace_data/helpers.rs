use crate::logic::date_key::local_timestamp_ms;
use crate::logic::workspace_data::{Task, TaskPriority};
use chrono::NaiveDate;

pub fn ts(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    local_timestamp_ms(
        NaiveDate::from_ymd_opt(year, month, day).expect("valid date"),
        hour,
        minute,
    )
}

pub fn make_task() -> Task {
    Task {
        id: "task-1".to_string(),
        title: "示例待办".to_string(),
        description: String::new(),
        list_id: "life".to_string(),
        due_date: None,
        due_time: None,
        reminder_lead_minutes: None,
        reminder_fired_key: None,
        priority: TaskPriority::P4,
        subtasks: Vec::new(),
        recurrence: None,
        recurrence_index: None,
        series_id: None,
        done: false,
        completed_at: None,
        created_at: ts(2026, 12, 1, 9, 0),
    }
}

pub fn task_with(configure: impl FnOnce(&mut Task)) -> Task {
    let mut task = make_task();
    configure(&mut task);
    task
}
